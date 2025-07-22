use std::borrow::BorrowMut;
use std::borrow::Cow;
use std::convert::TryFrom;
use std::convert::TryInto;
use std::io;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ops::Range;
use std::sync::Arc;

use crate::Atom;
use crate::BinarySource;
use crate::BytesBinarySource;
use crate::Domain;
use crate::DomainDecode;
use crate::DomainEncode;
use crate::IOValue;
use crate::IOValueDomainDecode;
use crate::IOValueReader;
use crate::NoEmbeddedDomainCodec;
use crate::PackedReader;
use crate::PackedWriter;
use crate::Reader;
use crate::SignedInteger;
use crate::TreeValueReader;
use crate::Value;
use crate::ValueClass;
use crate::ValueImpl;
use crate::ValueObject;
use crate::ValueReader;
use crate::Writer;
use crate::error::SyntaxError;
use crate::reader::NextToken;
use crate::reader::ReaderResult;
use crate::value_eq;
use crate::write_value;

use super::constants::Tag;
use super::reader::signed_integer_from_slice;

/// INVARIANT: the index will be None iff (D is IOValue **or** there are no Ds in our value).
type EmbeddedIndex<D> = Option<Box<Arc<[(Range<usize>, D)]>>>;

pub trait Packed: Deref<Target = [u8]> + Clone + Sync + Send {}

impl<'a> Packed for &'a [u8] {}
impl Packed for Arc<[u8]> {}

#[derive(Clone)]
pub struct View<D: Domain, P: Packed> {
    packed: P,
    embedded: EmbeddedIndex<D>,
    annotation_offset_and_flags: usize,
    value_range: Range<usize>,
}

struct IndexInProgress<'dec, D, Dec> {
    embedded: Vec<(Range<usize>, D)>,
    dec: &'dec mut Dec,
}

struct Indexer<'dec, P: Packed, D: Domain, Dec: DomainDecode<D>> {
    packed: P,
    offset: usize,

    /// INVARIANT: index will be None iff (D is IOValue **or** we are in inner_new, rescanning an interior previously-indexed value)
    index: Option<IndexInProgress<'dec, D, Dec>>,
}

#[inline(always)]
fn at(packed: &[u8], i: usize) -> ReaderResult<u8> {
    match packed.get(i) {
        Some(v) => Ok(*v),
        None => Err(SyntaxError::eof().at(None)),
    }
}

#[inline(always)]
fn tag_at(packed: &[u8], i: usize) -> ReaderResult<Tag> {
    Ok(Tag::try_from(at(packed, i)?).map_err(|i| SyntaxError::from(i).at(None))?)
}

fn varint(packed: &[u8], mut i: usize) -> ReaderResult<(u64, usize)> {
    let mut shift = 0;
    let mut acc: u64 = 0;
    loop {
        let v = at(packed, i)?;
        i = i + 1;
        if shift == 63 && v > 1 { Err(SyntaxError::new(None, "PackedReader length too long"))? }
        acc |= ((v & 0x7f) as u64) << shift;
        shift += 7;
        if v & 0x80 == 0 { return Ok((acc, i)) }
        if shift >= 70 { Err(SyntaxError::new(None, "PackedReader length too long"))? }
    }
}

impl<'dec, P: Packed, D: Domain, Dec: DomainDecode<D>> Indexer<'dec, P, D, Dec> {
    fn skip_annotations(&mut self) -> ReaderResult<()> {
        loop {
            if tag_at(&self.packed, self.offset)? == Tag::Annotation {
                self.skip_annotation()?;
            } else {
                return Ok(());
            }
        }
    }

    fn tag(&mut self) -> ReaderResult<Tag> {
        let tag = tag_at(&self.packed, self.offset)?;
        Ok(tag)
    }

    fn varint(&mut self) -> ReaderResult<u64> {
        let (n, i) = varint(&self.packed, self.offset + 1)?;
        self.offset = i;
        Ok(n)
    }

    fn skip_annotation(&mut self) -> ReaderResult<()> {
        self.offset += 1;
        let saved = self.index.take();
        self.skip_value()?;
        self.index = saved;
        Ok(())
    }

    fn skip_value(&mut self) -> ReaderResult<()> {
        loop {
            match self.tag()? {
                Tag::False => self.offset += 1,
                Tag::True => self.offset += 1,
                Tag::End => Err(SyntaxError::new(Some(self.offset), "Unexpected end tag"))?,
                Tag::Annotation => {
                    self.skip_annotation()?;
                    continue;
                }
                Tag::Embedded => {
                    let pos = self.offset;
                    self.offset += 1;
                    if let Some(p) = &mut self.index {
                        let mut r = BytesBinarySource::new(&self.packed[self.offset ..]).into_packed();
                        let d = p.dec.decode_embedded::<_, ViewValueReader>(&mut r, true)?;
                        let endpos = self.offset + r.source.index as usize;
                        p.embedded.push((pos .. endpos, d));
                        self.offset = endpos;
                    } else {
                        continue;
                    }
                }
                Tag::Ieee754 | Tag::SignedInteger | Tag::ByteString => {
                    let n = self.varint()?;
                    self.offset += n as usize;
                }
                Tag::String | Tag::Symbol => {
                    let n = self.varint()?;
                    std::str::from_utf8(&self.packed[self.offset .. self.offset + (n as usize)])
                        .map_err(|_| SyntaxError::new(Some(self.offset), "Invalid UTF-8"))?;
                    self.offset += n as usize;
                }
                Tag::Record | Tag::Sequence | Tag::Set | Tag::Dictionary => {
                    self.offset += 1;
                    while tag_at(&self.packed, self.offset)? != Tag::End {
                        self.skip_value()?;
                    }
                    self.offset += 1;
                }
            }
            return Ok(());
        }
    }

    fn construct(mut self, read_annotations: bool) -> ReaderResult<View<D, P>> {
        let annotation_offset = self.offset;
        self.skip_annotations()?;
        let value_start = self.offset;
        self.skip_value()?;
        let value_end = self.offset;
        if value_end > self.packed.len() { Err(SyntaxError::eof().at(Some(self.packed.len())))? }
        Ok(View::mk(self.packed,
                    self.index.and_then(|i| i.embedded_index()),
                    if read_annotations { annotation_offset } else { value_start },
                    read_annotations,
                    value_start .. value_end))
    }
}

impl<'dec, D, Dec> IndexInProgress<'dec, D, Dec> {
    fn embedded_index(self) -> EmbeddedIndex<D> {
        if self.embedded.is_empty() {
            None
        } else {
            Some(Box::new(Arc::from(self.embedded)))
        }
    }
}

const fn mk_annotation_offset_and_flags(annotation_offset: usize, include_annotations: bool) -> usize {
    (annotation_offset << 1) | (if include_annotations { 1 } else { 0 })
}

impl<D: Domain> View<D, &'static [u8]> {
    /// Unsafe: assumes the packed data given to it
    ///  - is valid,
    ///  - is well-formed,
    ///  - does not immediately start with an annotation, and
    ///  - either
    ///     - D is IOValue, or
    ///     - D is not IOValue but no embedded values are contained.
    pub const unsafe fn static_unchecked(packed: &'static [u8]) -> Self {
        View {
            packed,
            embedded: None,
            annotation_offset_and_flags: mk_annotation_offset_and_flags(0, true),
            value_range: (0 .. packed.len()),
        }
    }
}

impl<D: Domain, P: Packed> View<D, P> {
    #[inline(always)]
    fn mk(
        packed: P,
        embedded: EmbeddedIndex<D>,
        annotation_offset: usize,
        include_annotations: bool,
        value_range: Range<usize>,
    ) -> Self {
        let result = View {
            packed,
            embedded,
            annotation_offset_and_flags: mk_annotation_offset_and_flags(annotation_offset,
                                                                        include_annotations),
            value_range,
        };
        // eprintln!("E len={} embedded={:?} a_off={} v_range={:?}",
        //           result.packed.len(),
        //           result.embedded,
        //           result.annotation_offset,
        //           result.value_range);
        result
    }

    fn annotation_offset(&self) -> usize {
        self.annotation_offset_and_flags >> 1
    }

    fn include_annotations(&self) -> bool {
        (self.annotation_offset_and_flags & 1) != 0
    }

    pub fn new<Dec: DomainDecode<D>>(packed: P, dec: &mut Dec, read_annotations: bool) -> ReaderResult<Self> {
        Self::new_offset(packed, dec, 0, read_annotations)
    }

    fn embedded_slice(&self) -> Option<&[(Range<usize>, D)]> {
        match &self.embedded {
            None => None,
            Some(e) => {
                let lo = e.partition_point(|(r, _)| r.end <= self.annotation_offset());
                let hi = e.partition_point(|(r, _)| r.start < self.value_range.end);
                if hi > lo {
                    Some(&e[lo..hi])
                } else {
                    None
                }
            }
        }
    }

    pub fn trim(&self) -> View<D, Arc<[u8]>> {
        View::mk(
            self.packed[self.annotation_offset() .. self.value_range.end].into(),
            self.embedded_slice().map(|es| Box::new(Arc::from(es.iter().map(|(r, v)| {
                ((r.start - self.annotation_offset()) .. (r.end - self.annotation_offset()),
                 v.clone())
            }).collect::<Vec<_>>()))),
            0,
            self.include_annotations(),
            self.value_range.start - self.annotation_offset()
                .. self.value_range.end - self.annotation_offset())
    }

    /// Drops the cache of parsed embedded values of type `D`, and switches interpretation of
    /// embedded values to `IOValue`. This switching behaviour is safe because, when no cache
    /// is present, if an embedded value is requested, its plain value is used; no decoding is
    /// necessary.
    pub fn viewing_embeddeds_as_iovalues(&self) -> View<IOValue, P> {
        View::mk(self.packed.clone(),
                 None,
                 self.annotation_offset(),
                 self.include_annotations(),
                 self.value_range.clone())
    }

    pub fn _new_offset<Dec: DomainDecode<D>>(
        packed: P,
        dec: Option<&mut Dec>,
        offset: usize,
        read_annotations: bool,
    ) -> ReaderResult<Self> {
        (Indexer {
            packed,
            offset,
            index: dec.map(|dec| IndexInProgress {
                embedded: Vec::new(),
                dec
            }),
        }).construct(read_annotations)
    }

    pub fn new_offset<Dec: DomainDecode<D>>(
        packed: P,
        dec: &mut Dec,
        offset: usize,
        read_annotations: bool,
    ) -> ReaderResult<Self> {
        Self::_new_offset(packed, Some(dec), offset, read_annotations)
    }

    fn inner_new(&self, offset: usize) -> ReaderResult<Self> {
        let mut v = (Indexer::<_, _, NoEmbeddedDomainCodec> {
            packed: self.packed.clone(),
            offset,
            index: None,
        }).construct(self.include_annotations())?;
        v.embedded = self.embedded.clone();
        Ok(v)
    }

    #[inline(always)]
    fn tag(&self) -> Tag {
        tag_at(self.packed.as_ref(), self.value_range.start).unwrap()
    }

    #[inline(always)]
    fn varint(&self) -> (u64, usize) {
        varint(self.packed.as_ref(), self.value_range.start + 1).unwrap()
    }

    #[inline(always)]
    fn sub(&self, offset: usize, len: usize) -> &[u8] {
        let packed = self.packed.as_ref();
        &packed[offset .. offset + len]
    }

    #[inline(always)]
    fn atom_chunk(&self) -> &[u8] {
        let (n, i) = self.varint();
        self.sub(i, n as usize)
    }

    #[inline(always)]
    fn signed_integer(&self, offset: usize, len: usize) -> SignedInteger {
        if len == 0 {
            return 0.into();
        }
        let bs = self.sub(offset, len);
        signed_integer_from_slice(bs)
    }
}

impl<P: Packed> View<IOValue, P> {
    pub fn new_iovalue(packed: P, read_annotations: bool) -> ReaderResult<Self> {
        Self::new_iovalue_offset(packed, 0, read_annotations)
    }

    pub fn new_iovalue_offset(
        packed: P,
        offset: usize,
        read_annotations: bool
    ) -> ReaderResult<Self> {
        (Indexer::<_, IOValue, IOValueDomainDecode> {
            packed,
            offset,
            index: None,
        }).construct(read_annotations)
    }
}

impl<D: Domain, P: Packed + 'static> Deref for View<D, P> {
    type Target = ValueObject<D>;

    fn deref(&self) -> &Self::Target {
        self
    }
}

impl<D: Domain, P: Packed + 'static> ValueImpl<D> for View<D, P> {
    fn write(&self, w: &mut dyn Writer, enc: &mut dyn DomainEncode<D>) -> io::Result<()> {
        let should_write_annotations = w.should_write_annotations() && self.include_annotations();
        match w.specialized() {
            Some(("packed", mut wr)) if should_write_annotations => {
                if self.embedded.is_some() {
                    let packed = self.packed.as_ref();
                    let mut lo = self.annotation_offset();
                    if let Some(es) = self.embedded_slice() {
                        for (range, d) in es.iter() {
                            wr.write_all(&packed[lo .. range.start + 1 /* get the Tag::Embedded too */])?;
                            lo = range.end;
                            enc.encode_embedded(&mut PackedWriter::new(&mut wr), d)?;
                        }
                    }
                    wr.write_all(&packed[lo .. self.value_range.end])
                } else {
                    wr.write_all(&self.packed.as_ref()[self.annotation_offset() .. self.value_range.end])
                }
            }
            _ => write_value(w, self, enc)
        }
    }

    fn owned_value(&self) -> Value<D> {
        Value::new(self.trim())
    }

    fn value_class(&self) -> ValueClass {
        match self.tag().into() {
            NextToken::Annotation => unreachable!(),
            NextToken::Value(v) => v,
            NextToken::End => unreachable!(),
        }
    }

    fn as_atom(&self) -> Option<Atom<'_>> {
        match self.tag() {
            Tag::False => Some(Atom::Boolean(false)),
            Tag::True => Some(Atom::Boolean(true)),
            Tag::Ieee754 => self.as_double().map(|f| Atom::Double(f)),
            Tag::SignedInteger => self.as_signed_integer().map(|i| Atom::SignedInteger(i)),
            Tag::String => self.as_string().map(|s| Atom::String(s)),
            Tag::ByteString => self.as_bytestring().map(|bs| Atom::ByteString(bs)),
            Tag::Symbol => self.as_symbol().map(|s| Atom::Symbol(s)),
            _ => None,
        }
    }

    fn as_boolean(&self) -> Option<bool> {
        match self.tag() {
            Tag::False => Some(false),
            Tag::True => Some(true),
            _ => None,
        }
    }

    fn as_double(&self) -> Option<f64> {
        match self.tag() {
            Tag::Ieee754 => {
                let (n, i) = self.varint();
                match n {
                    8 => Some(f64::from_be_bytes(self.sub(i, n as usize).try_into().unwrap())),
                    _ => None
                }
            }
            _ => None,
        }
    }

    fn as_signed_integer(&self) -> Option<Cow<'_, SignedInteger>> {
        match self.tag() {
            Tag::SignedInteger => {
                let (n, i) = self.varint();
                Some(Cow::Owned(self.signed_integer(i, n as usize)))
            }
            _ => None,
        }
    }

    fn as_string(&self) -> Option<Cow<'_, str>> {
        match self.tag() {
            Tag::String => Some(Cow::Borrowed(unsafe {
                // SAFETY: we already checked in the View constructor
                std::str::from_utf8_unchecked(self.atom_chunk())
            })),
            _ => None,
        }
    }

    fn as_bytestring(&self) -> Option<Cow<'_, [u8]>> {
        match self.tag() {
            Tag::ByteString => Some(Cow::Borrowed(self.atom_chunk())),
            _ => None,
        }
    }

    fn as_symbol(&self) -> Option<Cow<'_, str>> {
        match self.tag() {
            Tag::Symbol => Some(Cow::Borrowed(unsafe {
                // SAFETY: we already checked in the View constructor
                std::str::from_utf8_unchecked(self.atom_chunk())
            })),
            _ => None,
        }
    }

    fn is_record(&self) -> bool {
        self.tag() == Tag::Record
    }

    fn label(&self) -> Value<D> {
        if !self.is_record() { panic!("Not a record") }
        Value::new(self.inner_new(self.value_range.start + 1).unwrap())
    }

    fn is_sequence(&self) -> bool {
        self.tag() == Tag::Sequence
    }

    fn len(&self) -> usize {
        match self.tag() {
            Tag::Record | Tag::Sequence | Tag::Set => self.iter().count(),
            Tag::Dictionary => self.entries().count(),
            _ => panic!("Has no length"),
        }
    }

    fn index(&self, i: usize) -> Value<D> {
        self.iter().nth(i).unwrap()
    }

    fn iter(&self) -> Box<dyn Iterator<Item = Value<D>> + '_> {
        let mut i = ViewIterator::inner_new(self.clone(), self.value_range.start + 1);
        match self.tag() {
            Tag::Record => { i.next(); () }
            Tag::Sequence => (),
            Tag::Set => (),
            _ => panic!("Not iterable"),
        }
        Box::new(i)
    }

    fn has(&self, v: &Value<D>) -> bool {
        self.iter().find(|e| value_eq(v, e)).is_some()
    }

    fn is_set(&self) -> bool {
        self.tag() == Tag::Set
    }

    fn get(&self, k: &Value<D>) -> Option<Value<D>> {
        for (kk, vv) in self.entries() {
            if value_eq(k, &kk) { return Some(vv); }
        }
        None
    }

    fn is_dictionary(&self) -> bool {
        self.tag() == Tag::Dictionary
    }

    fn entries(&self) -> Box<dyn Iterator<Item = (Value<D>, Value<D>)> + '_> {
        if !self.is_dictionary() { panic!("Not a dictionary") }
        Box::new(DictionaryAdapter(ViewIterator::inner_new(self.clone(), self.value_range.start + 1)))
    }

    fn as_embedded(&self) -> Option<Cow<'_, D>> {
        if self.tag() != Tag::Embedded { return None }
        match self.embedded.as_ref() {
            Some(e) => {
                Some(Cow::Borrowed(e.iter().find_map(|(r, d)| {
                    if r.start == self.value_range.start { Some(d) } else { None }
                }).unwrap()))
            }
            None => {
                // By INVARIANT, either D is IOValue or there are no Ds in our value.
                // Because self.tag() == Tag::Embedded, we know that there must be at least one D in our value.
                // Therefore, it must be the case that D is IOValue and we can construct a subview directly.
                let v: View<D, P> = self.inner_new(self.value_range.start + 1).unwrap();
                let v: Value<D> = Value::new(v);
                let v: Value<IOValue> = unsafe { std::mem::transmute(v) };
                let vv: IOValue = v.into();
                let v: D = unsafe { std::mem::transmute_copy(&vv) };
                std::mem::forget(vv);
                Some(Cow::Owned(v))
            }
        }
    }

    fn annotations(&self) -> Option<Cow<'_, [IOValue]>> {
        if self.value_range.start == self.annotation_offset() || !self.include_annotations() {
            None
        } else {
            let io_container = self.viewing_embeddeds_as_iovalues();
            let anns: Vec<IOValue> =
                AnnotationAdapter(ViewIterator::inner_new(io_container, self.annotation_offset())).collect();
            Some(Cow::Owned(anns))
        }
    }

    fn inner_peeled(&self) -> Option<Value<D>> {
        if self.value_range.start == self.annotation_offset() {
            None
        } else {
            Some(Value::new(View::mk(self.packed.clone(),
                                     self.embedded.clone(),
                                     self.value_range.start,
                                     self.include_annotations(),
                                     self.value_range.clone())))
        }
    }

    fn foreach_embedded(&self, f: &mut dyn FnMut(&D) -> Result<(), ()>) -> Result<(), ()>
    {
        match self.embedded_slice() {
            Some(ds) => {
                for (_, d) in ds.into_iter() {
                    f(d)?;
                }
                Ok(())
            },
            None => crate::repr::foreach_embedded(self, f)
        }
    }
}

crate::impl_value_methods!(D, {D: Domain, P: Packed + 'static}, View<D, P>);

pub struct ViewStream<'dec, D: Domain, P: Packed, Dec: DomainDecode<D>> {
    buf: P,
    dec: Option<&'dec mut Dec>,
    offset: usize,
    read_annotations: bool,
    phantom: PhantomData<D>,
}

impl<'dec, D: Domain, P: Packed, Dec: DomainDecode<D>> ViewStream<'dec, D, P, Dec> {
    pub fn new(buf: P, dec: &'dec mut Dec, read_annotations: bool) -> Self {
        ViewStream {
            buf,
            dec: Some(dec),
            offset: 0,
            read_annotations,
            phantom: PhantomData,
        }
    }

    pub fn read_annotations(mut self, read_annotations: bool) -> Self {
        self.read_annotations = read_annotations;
        self
    }

    pub fn read_all(&mut self) -> ReaderResult<Vec<View<D, P>>> {
        self.collect()
    }

    pub fn offset(&self) -> usize {
        self.offset
    }
}

impl<P: Packed> ViewStream<'static, IOValue, P, IOValueDomainDecode> {
    pub fn new_iovalues(buf: P, read_annotations: bool) -> Self {
        ViewStream {
            buf,
            dec: None,
            offset: 0,
            read_annotations,
            phantom: PhantomData,
        }
    }
}

impl<'dec, D: Domain, P: Packed, Dec: DomainDecode<D>> Iterator for ViewStream<'dec, D, P, Dec> {
    type Item = ReaderResult<View<D, P>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.offset >= self.buf.len() {
            None
        } else {
            let dec: Option<&mut Dec> = self.dec.as_mut().map(|dec| dec.borrow_mut());
            match View::_new_offset(
                self.buf.clone(),
                dec,
                self.offset,
                self.read_annotations,
            ) {
                Ok(v) => {
                    self.offset = v.value_range.end;
                    Some(Ok(v))
                }
                Err(e) => Some(Err(e)),
            }
        }
    }
}

pub struct ViewIterator<V> {
    container: V,
    offset: usize,
}

impl<D: Domain, P: Packed> ViewIterator<View<D, P>> {
    pub fn inner_new(container: View<D, P>, offset: usize) -> Self {
        ViewIterator { container, offset }
    }
}

impl<D: Domain, P: Packed + 'static> Iterator for ViewIterator<View<D, P>> {
    type Item = Value<D>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Ok(Tag::End) = tag_at(self.container.packed.as_ref(), self.offset) {
            None
        } else {
            let v = View::inner_new(&self.container, self.offset).unwrap();
            self.offset = v.value_range.end;
            Some(Value::new(v))
        }
    }
}

pub struct DictionaryAdapter<Repr>(pub ViewIterator<Repr>);

impl<D: Domain, P: Packed + 'static> Iterator for DictionaryAdapter<View<D, P>> {
    type Item = (Value<D>, Value<D>);

    fn next(&mut self) -> Option<Self::Item> {
        let k = self.0.next()?;
        let v = self.0.next()?;
        Some((k, v))
    }
}

pub struct AnnotationAdapter<Repr>(pub ViewIterator<Repr>);

impl<P: Packed + 'static> Iterator for AnnotationAdapter<View<IOValue, P>> {
    type Item = IOValue;

    fn next(&mut self) -> Option<Self::Item> {
        if let Ok(Tag::Annotation) = tag_at(self.0.container.packed.as_ref(), self.0.offset) {
            self.0.offset += 1;
            self.0.next().map(IOValue)
        } else {
            None
        }
    }
}

pub struct ViewValueReader;

impl<D: Domain> ValueReader<D> for ViewValueReader {
    fn read<'de, R: crate::Reader<'de> + ?Sized, Dec: DomainDecode<D>>(
        r: &mut R,
        read_annotations: bool,
        dec: &mut Dec,
    ) -> ReaderResult<Value<D>> {
        match r.specialized() {
            Some(("packed", mut source)) => {
                let start = source.mark()?;
                let mut inner = PackedReader::new(&mut source);
                inner.skip_value()?;
                let end = source.mark()?;
                let count = (end - start) as u64;
                source.restore(start)?;
                let bs = source.readbytes(count)?;
                source.restore(end)?;
                Ok(Value::new(View::new(Arc::from(bs), dec, read_annotations)?))
            }
            _ => TreeValueReader::read(r, read_annotations, dec),
        }
    }
}

impl IOValueReader for ViewValueReader {
    fn read_iovalue<'de, R: crate::Reader<'de> + ?Sized>(
        r: &mut R,
        read_annotations: bool,
    ) -> ReaderResult<IOValue> {
        match r.specialized() {
            Some(("packed", mut source)) => {
                let start = source.mark()?;
                let mut inner = PackedReader::new(&mut source);
                inner.skip_value()?;
                let end = source.mark()?;
                let count = (end - start) as u64;
                source.restore(start)?;
                let bs = source.readbytes(count)?;
                source.restore(end)?;
                Ok(IOValue::new(View::new_iovalue(Arc::from(bs), read_annotations)?))
            }
            _ => TreeValueReader::read_iovalue(r, read_annotations),
        }
    }
}
