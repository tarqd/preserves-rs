use crate::Domain;
use crate::ValueClass;
use crate::AtomClass;
use crate::Atom;
use crate::error::Error;
use crate::error::ExpectedKind;
use crate::error::SyntaxError;

#[cfg(feature = "view-by-default")]
use crate::ViewValueReader;
#[cfg(not(feature = "view-by-default"))]
use crate::TreeValueReader;

use num_bigint::BigInt;
use num_traits::cast::{FromPrimitive, ToPrimitive};

use std::borrow::Cow;
use std::convert::TryFrom;
use std::convert::TryInto;
use std::io;
use std::marker::PhantomData;

use super::constants::Tag;
use super::super::{
    CompoundClass,

    boundary as B,
    reader::{
        NextToken,
        Reader,
        ReaderResult,
    },
    signed_integer::SignedInteger,
    source::BinarySource,
};

pub struct PackedReader<'de, S: BinarySource<'de>> {
    pub source: S,
    phantom: PhantomData<&'de ()>,
}

impl<'de, S: BinarySource<'de>> BinarySource<'de> for PackedReader<'de, S> {
    #[inline(always)]
    fn mark(&mut self) -> io::Result<usize> {
        self.source.mark()
    }
    #[inline(always)]
    fn restore(&mut self, mark: usize) -> io::Result<()> {
        self.source.restore(mark)
    }
    #[inline(always)]
    fn skip(&mut self) -> io::Result<()> {
        self.source.skip()
    }
    #[inline(always)]
    fn peek(&mut self) -> io::Result<Option<u8>> {
        self.source.peek()
    }
    #[inline(always)]
    fn readbytes(&mut self, count: u64) -> ReaderResult<Cow<'de, [u8]>> {
        self.source.readbytes(count)
    }
    #[inline(always)]
    fn readbytes_into(&mut self, bs: &mut [u8]) -> ReaderResult<()> {
        self.source.readbytes_into(bs)
    }
    #[inline(always)]
    fn input_position(&mut self) -> Option<usize> {
        self.source.input_position()
    }
    #[inline(always)]
    fn discard(&mut self, count: u64) -> ReaderResult<()> {
        self.source.discard(count)
    }
    #[inline(always)]
    fn read_to_end(&mut self) -> ReaderResult<Cow<'de, [u8]>> {
        self.source.read_to_end()
    }
}

pub fn signed_integer_from_slice(bs: &[u8]) -> SignedInteger {
    let len = bs.len();

    if len == 0 {
        return 0.into();
    }

    if (bs[0] & 0x80) == 0 {
        // Positive or zero.
        let mut i = 0;
        while i < len && bs[i] == 0 { i += 1; }
        if len - i <= 16 {
            let mut v: u128 = 0;
            for b in &bs[i..] { v = v << 8 | (*b as u128); }
            SignedInteger::from(v)
        } else {
            SignedInteger::from(Cow::Owned(BigInt::from_bytes_be(num_bigint::Sign::Plus, &bs[i..])))
        }
    } else {
        // Negative.
        let mut i = 0;
        while i < len && bs[i] == 0xff { i += 1; }
        if len - i <= 16 {
            let mut v: i128 = -1;
            for b in &bs[i..] { v = v << 8 | (*b as i128); }
            SignedInteger::from(v)
        } else {
            SignedInteger::from(Cow::Owned(BigInt::from_signed_bytes_be(&bs)))
        }
    }
}

impl<'de, S: BinarySource<'de>> PackedReader<'de, S> {
    #[inline(always)]
    pub fn new(source: S) -> Self {
        PackedReader { source, phantom: PhantomData }
    }

    fn out_of_range<I: Into<BigInt>>(&mut self, i: I) -> Error {
        Reader::wrap_syntax_error(self, SyntaxError::NumberOutOfRange(i.into()))
    }

    fn syntax_error(&mut self, message: &str) -> Error {
        Reader::wrap_syntax_error(self, SyntaxError::Message(message.to_string()))
    }

    fn expected(&mut self, k: ExpectedKind) -> Error {
        Reader::wrap_syntax_error(self, SyntaxError::Expected(k))
    }

    #[inline(always)]
    fn varint(&mut self) -> ReaderResult<u64> {
        let mut shift = 0;
        let mut acc: u64 = 0;
        loop {
            let v = self.read()?;
            if shift == 63 && v > 1 { Err(self.syntax_error("PackedReader length too long"))? }
            acc |= ((v & 0x7f) as u64) << shift;
            shift += 7;
            if v & 0x80 == 0 { return Ok(acc) }
            if shift >= 70 { Err(self.syntax_error("PackedReader length too long"))? }
        }
    }

    #[inline(always)]
    pub fn peekend(&mut self) -> ReaderResult<bool> {
        if self.peek()? == Some(Tag::End.into()) {
            self.skip()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn invalid_tag(&mut self, i: super::constants::InvalidTag) -> Error {
        Reader::wrap_syntax_error(self, SyntaxError::from(i))
    }

    #[inline(always)]
    fn peek_next_nonannotation_tag(&mut self) -> ReaderResult<Tag> {
        loop {
            match Tag::try_from(self.peek_noeof()?).map_err(|i| self.invalid_tag(i))? {
                Tag::Annotation => {
                    self.skip()?;
                    self.skip_value()?;
                },
                other => return Ok(other),
            }
        }
    }

    fn next_atomic(&mut self, expected_tag: Tag, k: ExpectedKind) -> ReaderResult<Cow<'de, [u8]>> {
        let actual_tag = self.peek_next_nonannotation_tag()?;
        if actual_tag == expected_tag {
            self.skip()?;
            let count = self.varint()?;
            Ok(self.readbytes(count)?)
        } else {
            Err(self.expected(k))
        }
    }

    fn next_compound(&mut self, expected_tag: Tag, k: ExpectedKind) -> ReaderResult<()>
    {
        let actual_tag = self.peek_next_nonannotation_tag()?;
        if actual_tag == expected_tag {
            self.skip()?;
            Ok(())
        } else {
            Err(self.expected(k))
        }
    }

    #[inline(always)]
    fn read_signed_integer(&mut self, count: u64) -> ReaderResult<SignedInteger> {
        let count_u64 = count;
        let count: usize = count.try_into().map_err(
            |_| self.syntax_error("Signed integer too long"))?;

        if count == 0 {
            return Ok(SignedInteger::from(0_i128));
        }

        if count > 16 {
            let bs = self.readbytes(count_u64)?;
            Ok(signed_integer_from_slice(&bs))
        } else {
            let first_byte = self.read()?;
            let prefix_byte = if (first_byte & 0x80) == 0 { 0x00 } else { 0xff };
            let mut bs = [prefix_byte; 16];
            bs[16 - count] = first_byte;
            self.readbytes_into(&mut bs[16 - (count - 1)..])?;
            Ok(SignedInteger::from(i128::from_be_bytes(bs)))
        }
    }

    #[inline(always)]
    fn next_unsigned<T: FromPrimitive, F>(&mut self, f: F) -> ReaderResult<T>
    where
        F: FnOnce(u128) -> Option<T>
    {
        let tag = self.peek_next_nonannotation_tag()?;
        match tag {
            Tag::SignedInteger => {
                self.skip()?;
                let count = self.varint()?;
                let n = &self.read_signed_integer(count)?;
                let i = n.try_into().map_err(|_| self.out_of_range(n))?;
                f(i).ok_or_else(|| self.out_of_range(i))
            }
            _ => Err(self.expected(ExpectedKind::SignedInteger)),
        }
    }

    #[inline(always)]
    fn next_signed<T: FromPrimitive, F>(&mut self, f: F) -> ReaderResult<T>
    where
        F: FnOnce(i128) -> Option<T>
    {
        let tag = self.peek_next_nonannotation_tag()?;
        match tag {
            Tag::SignedInteger => {
                self.skip()?;
                let count = self.varint()?;
                let n = &self.read_signed_integer(count)?;
                let i = n.try_into().map_err(|_| self.out_of_range(n))?;
                f(i).ok_or_else(|| self.out_of_range(i))
            }
            _ => Err(self.expected(ExpectedKind::SignedInteger)),
        }
    }

    #[inline(always)]
    fn decodestr<'a>(&mut self, cow: Cow<'a, [u8]>) -> ReaderResult<Cow<'a, str>> {
        match cow {
            Cow::Borrowed(bs) =>
                Ok(Cow::Borrowed(std::str::from_utf8(bs).map_err(|_| self.syntax_error("Invalid UTF-8"))?)),
            Cow::Owned(bs) =>
                Ok(Cow::Owned(String::from_utf8(bs).map_err(|_| self.syntax_error("Invalid UTF-8"))?)),
        }
    }
}

impl From<Tag> for NextToken {
    #[inline(always)]
    fn from(tag: Tag) -> Self {
        match tag {
            Tag::False => NextToken::Value(ValueClass::Atomic(AtomClass::Boolean)),
            Tag::True => NextToken::Value(ValueClass::Atomic(AtomClass::Boolean)),
            Tag::Annotation => NextToken::Annotation,
            Tag::Embedded => NextToken::Value(ValueClass::Embedded),
            Tag::Ieee754 => NextToken::Value(ValueClass::Atomic(AtomClass::Double)),
            Tag::SignedInteger => NextToken::Value(ValueClass::Atomic(AtomClass::SignedInteger)),
            Tag::String => NextToken::Value(ValueClass::Atomic(AtomClass::String)),
            Tag::ByteString => NextToken::Value(ValueClass::Atomic(AtomClass::ByteString)),
            Tag::Symbol => NextToken::Value(ValueClass::Atomic(AtomClass::Symbol)),
            Tag::Record => NextToken::Value(ValueClass::Compound(CompoundClass::Record)),
            Tag::Sequence => NextToken::Value(ValueClass::Compound(CompoundClass::Sequence)),
            Tag::Set => NextToken::Value(ValueClass::Compound(CompoundClass::Set)),
            Tag::Dictionary => NextToken::Value(ValueClass::Compound(CompoundClass::Dictionary)),
            Tag::End => NextToken::End,
        }
    }
}

#[cfg(feature = "view-by-default")]
type SelectedValueReader = ViewValueReader;
#[cfg(not(feature = "view-by-default"))]
type SelectedValueReader = TreeValueReader;

impl<'de, S: BinarySource<'de>> Reader<'de> for PackedReader<'de, S> {
    type ValueReader<D: Domain> = SelectedValueReader;
    type IOValueReader = SelectedValueReader;

    fn peek_class(&mut self) -> ReaderResult<Option<NextToken>> {
        let tag = Tag::try_from(match self.peek()? {
            None => return Ok(None),
            Some(b) => b,
        }).map_err(|i| self.invalid_tag(i))?;
        Ok(Some(tag.into()))
    }

    fn wrap_syntax_error(&mut self, e: SyntaxError) -> Error {
        self.source.wrap_syntax_error(e)
    }

    fn skip_atom(&mut self) -> ReaderResult<()> {
        match Tag::try_from(self.read()?).map_err(|i| self.invalid_tag(i))? {
            Tag::False | Tag::True =>
                Ok(()),
            Tag::Ieee754 | Tag::SignedInteger | Tag::String | Tag::ByteString | Tag::Symbol => {
                let n = self.varint()?;
                self.discard(n)
            }
            _ => Err(self.syntax_error("Expected atomic value"))?,
        }
    }

    fn next_atom(&mut self) -> ReaderResult<Atom<'de>> {
        match Tag::try_from(self.read()?).map_err(|i| self.invalid_tag(i))? {
            Tag::False => Ok(Atom::Boolean(false)),
            Tag::True => Ok(Atom::Boolean(true)),
            Tag::Ieee754 => match self.varint()? {
                8 => {
                    let mut bs = [0; 8];
                    self.readbytes_into(&mut bs)?;
                    Ok(Atom::Double(f64::from_bits(u64::from_be_bytes(bs))))
                }
                other => Err(self.syntax_error(&format!("Invalid IEEE754 size {}", other)))?,
            }
            Tag::SignedInteger => {
                let count = self.varint()?;
                Ok(Atom::SignedInteger(Cow::Owned(self.read_signed_integer(count)?)))
            }
            Tag::String => {
                let count = self.varint()?;
                let bs = self.readbytes(count)?;
                Ok(Atom::String(self.decodestr(bs)?))
            }
            Tag::ByteString => {
                let count = self.varint()?;
                Ok(Atom::ByteString(self.readbytes(count)?))
            }
            Tag::Symbol => {
                let count = self.varint()?;
                let bs = self.readbytes(count)?;
                Ok(Atom::Symbol(self.decodestr(bs)?))
            }
            _ => Err(self.syntax_error("Expected atomic value"))?,
        }
    }

    #[inline(always)]
    fn boundary(&mut self, _b: &B::Type) -> ReaderResult<()> {
        Ok(())
    }

    #[inline(always)]
    fn open_record(&mut self) -> ReaderResult<()> {
        self.next_compound(Tag::Record, ExpectedKind::Record)
    }

    #[inline(always)]
    fn open_sequence(&mut self) -> ReaderResult<()> {
        self.next_compound(Tag::Sequence, ExpectedKind::Sequence)
    }

    #[inline(always)]
    fn open_set(&mut self) -> ReaderResult<()> {
        self.next_compound(Tag::Set, ExpectedKind::Set)
    }

    #[inline(always)]
    fn open_dictionary(&mut self) -> ReaderResult<()> {
        self.next_compound(Tag::Dictionary, ExpectedKind::Dictionary)
    }

    #[inline(always)]
    fn close_compound(&mut self, _b: &mut B::Type, _i: &B::Item) -> ReaderResult<bool> {
        Ok(self.peekend()?)
    }

    #[inline(always)]
    fn open_embedded(&mut self) -> ReaderResult<()> {
        self.next_compound(Tag::Embedded, ExpectedKind::Embedded)
    }

    #[inline(always)]
    fn close_embedded(&mut self) -> ReaderResult<()> {
        Ok(())
    }

    #[inline(always)]
    fn mark(&mut self) -> io::Result<usize> {
        self.source.mark()
    }

    #[inline(always)]
    fn restore(&mut self, mark: usize) -> io::Result<()> {
        self.source.restore(mark)
    }

    #[inline(always)]
    fn next_boolean(&mut self) -> ReaderResult<bool> {
        match self.peek_next_nonannotation_tag()? {
            Tag::False => { self.skip()?; Ok(false) }
            Tag::True => { self.skip()?; Ok(true) }
            _ => Err(self.expected(ExpectedKind::Boolean)),
        }
    }

    fn next_signedinteger(&mut self) -> ReaderResult<Cow<'de, SignedInteger>> {
        let tag = self.peek_next_nonannotation_tag()?;
        match tag {
            Tag::SignedInteger => {
                self.skip()?;
                let count = self.varint()?;
                Ok(Cow::Owned(self.read_signed_integer(count)?))
            }
            _ => Err(self.expected(ExpectedKind::SignedInteger)),
        }
    }

    fn next_i8(&mut self)  -> ReaderResult<i8>    { self.next_signed(|n| n.to_i8()) }
    fn next_i16(&mut self) -> ReaderResult<i16>   { self.next_signed(|n| n.to_i16()) }
    fn next_i32(&mut self) -> ReaderResult<i32>   { self.next_signed(|n| n.to_i32()) }
    fn next_i64(&mut self) -> ReaderResult<i64>   { self.next_signed(|n| n.to_i64()) }
    fn next_i128(&mut self) -> ReaderResult<i128> { self.next_signed(|n| n.to_i128()) }

    fn next_u8(&mut self)  -> ReaderResult<u8>    { self.next_unsigned(|n| n.to_u8()) }
    fn next_u16(&mut self) -> ReaderResult<u16>   { self.next_unsigned(|n| n.to_u16()) }
    fn next_u32(&mut self) -> ReaderResult<u32>   { self.next_unsigned(|n| n.to_u32()) }
    fn next_u64(&mut self) -> ReaderResult<u64>   { self.next_unsigned(|n| n.to_u64()) }
    fn next_u128(&mut self) -> ReaderResult<u128> { self.next_unsigned(|n| n.to_u128()) }

    fn next_double(&mut self) -> ReaderResult<f64> {
        match self.peek_next_nonannotation_tag()? {
            Tag::Ieee754 => {
                self.skip()?;
                match self.varint()? {
                    8 => {
                        let mut bs = [0; 8];
                        self.readbytes_into(&mut bs)?;
                        Ok(f64::from_bits(u64::from_be_bytes(bs)))
                    }
                    other => Err(self.syntax_error(&format!("Invalid IEEE754 size {}", other)))?,
                }
            }
            _ => Err(self.expected(ExpectedKind::Double)),
        }
    }

    fn next_str(&mut self) -> ReaderResult<Cow<'de, str>> {
        let bs = self.next_atomic(Tag::String, ExpectedKind::Symbol)?;
        Ok(self.decodestr(bs)?)
    }

    fn next_bytestring(&mut self) -> ReaderResult<Cow<'de, [u8]>> {
        self.next_atomic(Tag::ByteString, ExpectedKind::Symbol)
    }

    fn next_symbol(&mut self) -> ReaderResult<Cow<'de, str>> {
        let bs = self.next_atomic(Tag::Symbol, ExpectedKind::Symbol)?;
        Ok(self.decodestr(bs)?)
    }

    fn open_annotation(&mut self) -> ReaderResult<()> {
        if let Tag::Annotation = Tag::try_from(self.peek_noeof()?).map_err(|i| self.invalid_tag(i))? {
            Ok(self.skip()?)
        } else {
            Err(self.expected(ExpectedKind::Annotation))
        }
    }

    fn close_annotation(&mut self) -> ReaderResult<()> {
        Ok(())
    }

    fn specialized(&mut self) -> Option<(&str, &mut dyn BinarySource<'de>)> {
        Some(("packed", &mut self.source))
    }
}
