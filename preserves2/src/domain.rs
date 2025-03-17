use std::io;

use crate::Error;
use crate::ExpectedKind;
use crate::SyntaxError;
use crate::reader::ReaderResult;

use super::IOValueReader;
use super::Reader;
use super::Writer;
use super::Value;
use super::ValueReader;

pub trait Domain: std::fmt::Debug + Eq + std::hash::Hash + Ord + Clone + Sync + Send + 'static {
    type Decode: DomainDecode<Self> + Default;
    type Encode: DomainEncode<Self> + Default;
}

pub trait DomainDecode<D: Domain> {
    fn decode_embedded<'de, R: Reader<'de> + ?Sized, VR: IOValueReader + ValueReader<D> + ?Sized>(
        &mut self,
        r: &mut R,
        read_annotations: bool,
    ) -> ReaderResult<D> {
        self.decode_value(VR::read(r, read_annotations)?)
    }

    fn decode_value(&mut self, v: Value<D>) -> ReaderResult<D>;
}

pub trait DomainEncode<D: Domain> {
    fn encode_embedded(
        &mut self,
        w: &mut dyn Writer,
        d: &D,
    ) -> io::Result<()> {
        self.encode_value(d)?.write(w)
    }

    fn encode_value(&mut self, d: &D) -> io::Result<Value<D>>;
}

impl<'a, D: Domain, T: DomainDecode<D>> DomainDecode<D> for &'a mut T {
    fn decode_embedded<'de, R: Reader<'de> + ?Sized, VR: IOValueReader + ValueReader<D> + ?Sized>(
        &mut self,
        r: &mut R,
        read_annotations: bool,
    ) -> ReaderResult<D> {
        (**self).decode_embedded::<R, VR>(r, read_annotations)
    }

    fn decode_value(&mut self, v: Value<D>) -> ReaderResult<D> {
        (**self).decode_value(v)
    }
}

impl<'a, D: Domain, T: DomainEncode<D>> DomainEncode<D> for &'a mut T {
    fn encode_embedded(
        &mut self,
        w: &mut dyn Writer,
        d: &D,
    ) -> io::Result<()> {
        (**self).encode_embedded(w, d)
    }

    fn encode_value(&mut self, d: &D) -> io::Result<Value<D>> {
        (**self).encode_value(d)
    }
}

#[derive(Default)]
pub struct DefaultDomainCodec;

impl<D: Domain> DomainDecode<D> for DefaultDomainCodec {
    fn decode_embedded<'de, R: Reader<'de> + ?Sized, VR: IOValueReader + ValueReader<D> + ?Sized>(
        &mut self,
        r: &mut R,
        read_annotations: bool,
    ) -> ReaderResult<D> {
        D::Decode::default().decode_embedded::<R, VR>(r, read_annotations)
    }

    fn decode_value(&mut self, v: Value<D>) -> ReaderResult<D> {
        D::Decode::default().decode_value(v)
    }
}

impl<D: Domain> DomainEncode<D> for DefaultDomainCodec {
    fn encode_embedded(
        &mut self,
        w: &mut dyn Writer,
        d: &D,
    ) -> io::Result<()> {
        D::Encode::default().encode_embedded(w, d)
    }

    fn encode_value(&mut self, d: &D) -> io::Result<Value<D>> {
        D::Encode::default().encode_value(d)
    }
}

#[derive(Default)]
pub struct DebugDomainCodec;

impl<Err: Into<Error>, D: Domain + std::str::FromStr<Err = Err>> DomainDecode<D> for DebugDomainCodec {
    fn decode_embedded<'de, R: Reader<'de> + ?Sized, VR: IOValueReader + ValueReader<D> + ?Sized>(
        &mut self,
        r: &mut R,
        _read_annotations: bool,
    ) -> ReaderResult<D> {
        r.next_str()?.parse().map_err(|e: Err| e.into())
    }

    fn decode_value(&mut self, v: Value<D>) -> ReaderResult<D> {
        match v.as_string() {
            Some(s) => s.parse().map_err(|e: Err| e.into()),
            None => Err(SyntaxError::Expected(ExpectedKind::String).at(None)),
        }
    }
}

impl<D: Domain> DomainEncode<D> for DebugDomainCodec {
    fn encode_embedded(
        &mut self,
        w: &mut dyn Writer,
        d: &D,
    ) -> io::Result<()> {
        w.write_string(&format!("{:?}", d))
    }

    fn encode_value(&mut self, d: &D) -> io::Result<Value<D>> {
        Ok(Value::new(format!("{:?}", d)))
    }
}

#[derive(Default)]
pub struct NoEmbeddedDomainCodec;

impl<D: Domain> DomainDecode<D> for NoEmbeddedDomainCodec {
    fn decode_value(&mut self, _v: Value<D>) -> ReaderResult<D> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "Embedded values not supported here"))?
    }
}

impl<D: Domain> DomainEncode<D> for NoEmbeddedDomainCodec {
    fn encode_value(&mut self, _d: &D) -> io::Result<Value<D>> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "Embedded values not supported here"))
    }
}

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
pub enum NoEmbedded {}

impl Domain for NoEmbedded {
    type Decode = NoEmbeddedDomainCodec;
    type Encode = NoEmbeddedDomainCodec;
}
