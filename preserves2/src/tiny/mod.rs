pub use super::packed::view::Packed;

use crate::packed::reader::signed_integer_from_slice;
use crate::value_eq;
use crate::AtomClass;
use crate::CompoundClass;
use crate::Domain;
use crate::DomainDecode;
use crate::IOValue;
use crate::SignedInteger;
use crate::Value;
use crate::ValueClass;
use crate::ValueImpl;
use crate::ValueObject;

use std::borrow::Cow;
use std::convert::TryInto;
use std::io;
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;

pub fn tiny_view<const K: usize, D: Domain, P: Packed + 'static>(bs: P) -> io::Result<Value<D>> {
    Ok(TinyView::<K, _, _>::new(bs).owned_value())
}

pub fn iovalue_view<const K: usize, P: Packed + 'static>(bs: P) -> io::Result<IOValue> {
    Ok(tiny_view::<K, IOValue, P>(bs)?.into())
}

#[derive(Clone)]
pub struct TinyView<const K: usize, D: Domain, P: Packed> {
    packed: P,
    annotations_length: usize,
    pos: usize,
    index: Option<Arc<[usize]>>,
    phantom: PhantomData<D>
}

#[inline(always)]
fn tag_at<const K: usize>(packed: &[u8], pos: usize) -> u8 {
    packed[pos - K] >> 4
}

#[inline(always)]
fn length_at<const K: usize>(packed: &[u8], pos: usize) -> usize {
    let mut i = pos - K;
    let mut v = (packed[i] & 15) as usize;
    i += 1;
    while i < pos {
        v = (v << 8) | (packed[i] as usize);
        i += 1;
    }
    v
}

fn index_children<const K: usize>(packed: &[u8], pos: usize, limit: usize) -> Arc<[usize]> {
    let mut index = Vec::new();
    index.reserve(5);
    let mut offset = 0;
    while (pos - offset) > limit {
        index.push(offset);
        offset += K + length_at::<K>(packed, pos - offset);
    }
    index.reverse();
    index.into()
}

impl<const K: usize, D: Domain, P: Packed> TinyView<K, D, P> {
    pub fn new(packed: P) -> Self {
        let len = packed.len();
        TinyView::new_offset(packed, len)
    }

    pub fn new_offset(packed: P, pos: usize) -> Self {
        let is_annotated = tag_at::<K>(&packed, pos) == 15;
        let outer_len = length_at::<K>(&packed, pos);
        let annotations_length = if is_annotated {
            outer_len - K - length_at::<K>(&packed, pos - K)
        } else {
            0
        };
        let pos = if is_annotated { pos - K } else { pos };
        let len = if is_annotated { length_at::<K>(&packed, pos) } else { outer_len };
        let index = match tag_at::<K>(&packed, pos) {
            8 | 9 | 10 | 11 => Some(index_children::<K>(&packed, pos - K, pos - K - len)),
            _ => None,
        };
        TinyView {
            packed,
            annotations_length,
            pos,
            index,
            phantom: PhantomData,
        }
    }

    fn inner_new(&self, pos: usize) -> Self {
        Self::new_offset(self.packed.clone(), pos)
    }

    pub fn trim(&self) -> TinyView<K, D, Arc<[u8]>> {
        let width = self.annotations_length + self.data_len() + K;
        TinyView {
            packed: Arc::from(&self.packed[self.pos - width .. self.pos]),
            annotations_length: self.annotations_length,
            pos: width,
            index: self.index.clone(),
            phantom: PhantomData,
        }
    }

    #[inline(always)]
    pub fn tag(&self) -> u8 {
        return tag_at::<K>(&self.packed, self.pos)
    }

    #[inline(always)]
    pub fn data_len(&self) -> usize {
        return length_at::<K>(&self.packed, self.pos)
    }

    #[inline(always)]
    pub fn block(&self) -> &[u8] {
        return &self.packed[self.pos - K - self.data_len() .. self.pos - K]
    }
}

impl<const K: usize, D: Domain, P: Packed + 'static> ValueImpl<D> for TinyView<K, D, P> {
    fn owned_value(&self) -> Value<D> {
        Value(Arc::new(self.trim()))
    }

    fn value_class(&self) -> ValueClass {
        match self.tag() {
            0 | 1 => ValueClass::Atomic(AtomClass::Boolean),
            2 => ValueClass::Embedded,
            3 => ValueClass::Atomic(AtomClass::Double),
            4 => ValueClass::Atomic(AtomClass::SignedInteger),
            5 => ValueClass::Atomic(AtomClass::String),
            6 => ValueClass::Atomic(AtomClass::ByteString),
            7 => ValueClass::Atomic(AtomClass::Symbol),
            8 => ValueClass::Compound(CompoundClass::Record),
            9 => ValueClass::Compound(CompoundClass::Sequence),
            10 => ValueClass::Compound(CompoundClass::Set),
            11 => ValueClass::Compound(CompoundClass::Dictionary),
            _ => panic!("bad encoded tiny"),
        }
    }

    // TODO: specialize write_domain like packed view does

    fn as_boolean(&self) -> Option<bool> {
        match self.tag() {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn as_double(&self) -> Option<f64> {
        match self.tag() {
            3 => {
                match self.data_len() {
                    8 => Some(f64::from_be_bytes(self.block().try_into().unwrap())),
                    _ => None
                }
            }
            _ => None,
        }
    }

    fn as_signed_integer(&self) -> Option<Cow<'_, SignedInteger>> {
        match self.tag() {
            4 => {
                Some(Cow::Owned(signed_integer_from_slice(self.block())))
            }
            _ => None,
        }
    }

    fn as_string(&self) -> Option<Cow<'_, str>> {
        match self.tag() {
            5 => Some(Cow::Borrowed(unsafe {
                // SAFETY: we already checked in the View constructor
                // TODO: actually do this!!
                std::str::from_utf8_unchecked(self.block())
            })),
            _ => None,
        }
    }

    fn as_bytestring(&self) -> Option<Cow<'_, [u8]>> {
        match self.tag() {
            6 => Some(Cow::Borrowed(self.block())),
            _ => None,
        }
    }

    fn as_symbol(&self) -> Option<Cow<'_, str>> {
        match self.tag() {
            7 => Some(Cow::Borrowed(unsafe {
                // SAFETY: we already checked in the View constructor
                // TODO: actually do this!!
                std::str::from_utf8_unchecked(self.block())
            })),
            _ => None,
        }
    }

    fn is_record(&self) -> bool {
        self.tag() == 8
    }

    fn label(&self) -> Value<D> {
        if !ValueImpl::<D>::is_record(self) { panic!("Not a record") }
        Value::new(self.inner_new(self.pos - K))
    }

    fn is_sequence(&self) -> bool {
        self.tag() == 9
    }

    fn len(&self) -> usize {
        match self.index.as_ref() {
            None => panic!("Has no length"),
            Some(i) => match self.tag() {
                8 => i.len() - 1,
                9 | 10 => i.len(),
                11 => i.len() >> 1,
                _ => panic!("Should have no index"),
            }
        }
    }

    fn index(&self, i: usize) -> Value<D> {
        Value::new(self.inner_new(self.pos - self.index.as_ref().unwrap()[i]))
    }

    fn iter(&self) -> Box<dyn Iterator<Item = Value<D>> + '_> {
        let count = match self.index.as_ref() {
            None => panic!("Not iterable"),
            Some(i) => match self.tag() {
                8 => i.len() - 1,
                9 | 10 => i.len(),
                11 => panic!("Not iterable"),
                _ => panic!("Should have no index"),
            },
        };
        Box::new(TinyViewIterator::<K, _, _>::inner_new(self.packed.clone(), self.index.clone().unwrap(), self.pos - K, count))
    }

    fn has(&self, v: &Value<D>) -> bool {
        self.iter().find(|e| value_eq(v, e)).is_some()
    }

    fn is_set(&self) -> bool {
        self.tag() == 10
    }

    fn get(&self, key: &Value<D>) -> Option<Value<D>> {
        for (kk, vv) in self.entries() {
            if value_eq(key, &kk) { return Some(vv); }
        }
        None
    }

    fn is_dictionary(&self) -> bool {
        self.tag() == 11
    }

    fn entries(&self) -> Box<dyn Iterator<Item = (Value<D>, Value<D>)> + '_> {
        if !ValueImpl::<D>::is_dictionary(self) { panic!("Not a dictionary") }
        let count = self.index.as_ref().unwrap().len();
        Box::new(DictionaryAdapter(TinyViewIterator::<K, _, _>::inner_new(self.packed.clone(), self.index.clone().unwrap(), self.pos - K, count)))
    }

    fn as_embedded(&self) -> Option<Cow<'_, D>> {
        if self.tag() != 2 { return None }
        let e = self.inner_new(self.pos - K);
        let d = D::Decode::default().decode_value(Value::new(e)).ok()?;
        Some(Cow::Owned(d))
    }

    fn annotations(&self) -> Option<Cow<'_, [IOValue]>> {
        if self.annotations_length == 0 {
            None
        } else {
            let rhs = self.pos - K - self.data_len();
            let lhs = rhs - self.annotations_length;
            let ann_offsets = index_children::<K>(&self.packed, rhs, lhs);
            let count = ann_offsets.len();
            let anns: Vec<IOValue> =
                TinyViewIterator::<K, _, _>::inner_new(self.packed.clone(), ann_offsets, rhs, count)
                .map(|w| w.into())
                .collect();
            Some(Cow::Owned(anns))
        }
    }

    fn inner_peeled(&self) -> Option<Value<D>> {
        if self.annotations_length == 0 {
            None
        } else {
            Some(Value::new(TinyView::<K, D, P> {
                packed: self.packed.clone(),
                annotations_length: 0,
                pos: self.pos,
                index: self.index.clone(),
                phantom: PhantomData,
            }))
        }
    }
}

impl<const K: usize, D: Domain, P: Packed + 'static> Deref for TinyView<K, D, P> {
    type Target = ValueObject<D>;

    fn deref(&self) -> &Self::Target {
        self
    }
}

crate::impl_value_methods!(D, {const K: usize, D: Domain, P: Packed + 'static}, TinyView<K, D, P>);

struct TinyViewIterator<const K: usize, D: Domain, P: Packed> {
    packed: P,
    offsets: Arc<[usize]>,
    rhs: usize,
    count: usize,
    i: usize,
    phantom: PhantomData<D>
}

impl<const K: usize, D: Domain, P: Packed> TinyViewIterator<K, D, P> {
    fn inner_new(packed: P, offsets: Arc<[usize]>, rhs: usize, count: usize) -> Self {
        Self { packed, offsets, rhs, count, i: 0, phantom: PhantomData }
    }
}

impl<const K: usize, D: Domain, P: Packed + 'static> Iterator for TinyViewIterator<K, D, P> {
    type Item = Value<D>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.i < self.count {
            let i = self.i;
            self.i += 1;
            Some(Value::<D>::new(TinyView::<K, _, _>::new_offset(self.packed.clone(), self.rhs - self.offsets[i])))
        } else {
            None
        }
    }
}

struct DictionaryAdapter<I: Iterator>(I);

impl<const K: usize, D: Domain, P: Packed + 'static> Iterator for DictionaryAdapter<TinyViewIterator<K, D, P>> {
    type Item = (Value<D>, Value<D>);

    fn next(&mut self) -> Option<Self::Item> {
        let key = self.0.next()?;
        let v = self.0.next()?;
        Some((key, v))
    }
}
