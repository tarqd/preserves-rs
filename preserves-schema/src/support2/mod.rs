//! The runtime support library for compiled Schemas.

#[doc(hidden)]
/// Reexport lazy_static for generated code to use.
pub use lazy_static::lazy_static;

pub use preserves2;
pub use preserves2::boundary as B;
pub use preserves2::Reader;

pub use crate::support::interpret; // TODO: move this when switching over to preserves2 and support2

use preserves2::Domain;
use preserves2::IOValue;
use preserves2::NoEmbeddedDomainCodec;
use preserves2::Value;
use preserves2::packed::Packed;

use std::convert::From;
use std::convert::Into;
use std::convert::TryFrom;
use std::io;

use thiserror::Error;

/// Every [language][crate::define_language] implements [ValueCodec] as a marker trait.
pub trait ValueCodec {} // marker trait
impl ValueCodec for () {}

/// Implementors of [Parse] can produce instances of themselves from a [Value], given a
/// supporting [language][crate::define_language]. All Schema-compiler-produced types implement
/// [Parse].
pub trait Parse<L, D: Domain>: Sized {
    /// Decode the given `value` (using auxiliary structure from the `language` instance) to
    /// produce an instance of [Self].
    fn parse(language: L, value: &Value<D>) -> Result<Self, ParseError>;
}

impl<'a, T: ValueCodec, D: Domain> Parse<&'a T, D> for Value<D> {
    fn parse(_language: &'a T, value: &Value<D>) -> Result<Self, ParseError> {
        Ok(value.clone())
    }
}

/// Implementors of [Unparse] can convert themselves into a [Value], given a supporting
/// [language][crate::define_language]. All Schema-compiler-produced types implement [Unparse].
pub trait Unparse<L, D: Domain> {
    /// Encode `self` into a [Value] (using auxiliary structure from the `language` instance).
    fn unparse(&self, language: L) -> Value<D>;
}

impl<'a, T: ValueCodec, D: Domain> Unparse<&'a T, D> for Value<D> {
    fn unparse(&self, _language: &'a T) -> Value<D> {
        self.clone()
    }
}

/// Every [language][crate::define_language] implements [Codec], which supplies convenient
/// shorthand for invoking [Parse::parse] and [Unparse::unparse].
pub trait Codec<D: Domain> {
    /// Delegates to [`T::parse`][Parse::parse], using `self` as language and the given `value`
    /// as input.
    fn parse<'a, T: Parse<&'a Self, D>>(&'a self, value: &Value<D>) -> Result<T, ParseError>;
    /// Delegates to [`value.unparse`][Unparse::unparse], using `self` as language.
    fn unparse<'a, T: Unparse<&'a Self, D>>(&'a self, value: &T) -> Value<D>;
}

impl<L, D: Domain> Codec<D> for L {
    fn parse<'a, T: Parse<&'a L, D>>(&'a self, value: &Value<D>) -> Result<T, ParseError> {
        T::parse(self, value)
    }

    fn unparse<'a, T: Unparse<&'a L, D>>(&'a self, value: &T) -> Value<D> {
        value.unparse(self)
    }
}

/// Implementors of [Deserialize] can produce instances of themselves from a [Value]. All
/// Schema-compiler-produced types implement [Deserialize].
///
/// The difference between [Deserialize] and [Parse] is that implementors of [Deserialize] know
/// which [language][crate::define_language] to use.
pub trait Deserialize
where
    Self: Sized,
{
    fn deserialize<'de, R: Reader<'de>>(r: &mut R) -> Result<Self, ParseError>;
}

/// Extracts a simple literal term from a byte array using
/// [View][preserves2::packed::view::View]. No embedded values are permitted.
pub fn decode_lit<D: Domain, P: Packed + 'static>(bs: P) -> io::Result<Value<D>> {
    preserves2::packed::view(bs, Some(&mut NoEmbeddedDomainCodec))
}

/// When `D` can parse itself from an [IOValue], this function parses all embedded [IOValue]s
/// into `D`s.
pub fn decode_embedded<D: Domain>(v: &IOValue) -> Result<Value<D>, ParseError>
where
    for<'a> D: TryFrom<&'a IOValue, Error = ParseError>,
{
    preserves2::value_deepcopy_via(v.into(), &mut |d| Ok(Value::new(preserves2::Embedded::new(D::try_from(d)?))))
}

/// When `D` can unparse itself into an [IOValue], this function converts all embedded `D`s
/// into [IOValue]s.
pub fn encode_embedded<D: Domain>(v: &Value<D>) -> IOValue
where
    for<'a> IOValue: From<&'a D>,
{
    preserves2::value_deepcopy_via(v, &mut |d| Result::<_, std::convert::Infallible>::Ok(
        IOValue::new(preserves2::Embedded::new(IOValue::from(d)))))
        .unwrap().into()
}

/// Error value yielded when parsing of an [IOValue] into a Schema-compiler-produced type.
#[derive(Error, Debug)]
pub enum ParseError {
    /// Signalled when the input does not match the Preserves Schema associated with the type.
    #[error("Input not conformant with Schema: {0}")]
    ConformanceError(&'static str),
    /// Signalled when the underlying Preserves library signals an error.
    #[error(transparent)]
    Preserves(preserves2::error::Error),
}

impl From<preserves2::ExpectedKind> for ParseError {
    fn from(_v: preserves2::ExpectedKind) -> Self {
        ParseError::ConformanceError("preserves2::error::ExpectedKind")
    }
}

impl From<preserves2::error::ReadError> for ParseError {
    fn from(value: preserves2::error::ReadError) -> Self {
        preserves2::Error::from(value).into()
    }
}

impl From<preserves2::Error> for ParseError {
    fn from(value: preserves2::Error) -> Self {
        match value {
            preserves2::Error::Expected(expected_kind) => expected_kind.into(),
            _ => ParseError::Preserves(value),
        }
    }
}

impl From<io::Error> for ParseError {
    fn from(v: io::Error) -> Self {
        preserves2::Error::from(v).into()
    }
}

impl From<ParseError> for io::Error {
    fn from(v: ParseError) -> Self {
        match v {
            ParseError::ConformanceError(_) => io::Error::new(io::ErrorKind::InvalidData, v),
            ParseError::Preserves(e) => e.into(),
        }
    }
}

impl ParseError {
    /// Constructs a [ParseError::ConformanceError].
    pub fn conformance_error(context: &'static str) -> Self {
        ParseError::ConformanceError(context)
    }

    /// True iff `self` is a [ParseError::ConformanceError].
    pub fn is_conformance_error(&self) -> bool {
        return if let ParseError::ConformanceError(_) = self {
            true
        } else {
            false
        };
    }
}
