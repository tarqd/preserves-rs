//! The runtime support library for compiled Schemas.

#[doc(hidden)]
/// Reexport lazy_static for generated code to use.
pub use lazy_static::lazy_static;

pub use preserves;
pub use preserves::boundary as B;
pub use preserves::Error;
pub use preserves::Reader;
pub use preserves::ReaderResult;
pub use preserves::SyntaxError;

pub mod interpret;

use preserves::Domain;
use preserves::ExpectedKind;
use preserves::IOValue;
use preserves::NoEmbeddedDomainCodec;
use preserves::Value;
use preserves::packed::Packed;

use std::convert::From;
use std::convert::Into;
use std::convert::TryFrom;

/// Every [language][crate::define_language] implements [ValueCodec] as a marker trait.
pub trait ValueCodec {} // marker trait
impl ValueCodec for () {}

/// Implementors of [Parse] can produce instances of themselves from a [Value], given a
/// supporting [language][crate::define_language]. All Schema-compiler-produced types implement
/// [Parse].
pub trait Parse<L, D: Domain>: Sized {
    /// Decode the given `value` (using auxiliary structure from the `language` instance) to
    /// produce an instance of [Self].
    fn parse(language: L, value: &Value<D>) -> ReaderResult<Self>;
}

impl<'a, T: ValueCodec, D: Domain> Parse<&'a T, D> for Value<D> {
    fn parse(_language: &'a T, value: &Value<D>) -> ReaderResult<Self> {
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
    fn parse<'a, T: Parse<&'a Self, D>>(&'a self, value: &Value<D>) -> ReaderResult<T>;
    /// Delegates to [`value.unparse`][Unparse::unparse], using `self` as language.
    fn unparse<'a, T: Unparse<&'a Self, D>>(&'a self, value: &T) -> Value<D>;
}

impl<L, D: Domain> Codec<D> for L {
    fn parse<'a, T: Parse<&'a L, D>>(&'a self, value: &Value<D>) -> ReaderResult<T> {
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
    type Embedded: Domain;

    // TODO: rename this to deserialize. Or??
    fn deserialize_domain<
        'de,
        R: Reader<'de> + ?Sized,
        Dec: preserves::DomainDecode<Self::Embedded>
    >(r: &mut R, dec: &mut Dec) -> ReaderResult<Self>;

    fn deserialize<'de, R: Reader<'de> + ?Sized>(r: &mut R) -> ReaderResult<Self> {
        eprintln!("this function is going to be removed because there is no sensible default codec");
        Self::deserialize_domain(r, &mut NoEmbeddedDomainCodec)
    }
}

/// Extracts a simple literal term from a byte array using
/// [View][preserves::packed::view::View]. No embedded values are permitted.
pub fn decode_lit<D: Domain, P: Packed + 'static>(bs: P) -> ReaderResult<Value<D>> {
    preserves::packed::view(bs, &mut NoEmbeddedDomainCodec, false)
}

/// When `D` can parse itself from an [IOValue], this function parses all embedded [IOValue]s
/// into `D`s.
pub fn decode_embedded<D: Domain>(v: &IOValue) -> ReaderResult<Value<D>>
where
    for<'a> D: TryFrom<&'a IOValue, Error = Error>,
{
    preserves::value_deepcopy_via(v.into(), &mut |d| Ok(Value::new(preserves::Embedded::new(D::try_from(d)?))))
}

/// When `D` can unparse itself into an [IOValue], this function converts all embedded `D`s
/// into [IOValue]s.
pub fn encode_embedded<D: Domain>(v: &Value<D>) -> IOValue
where
    for<'a> IOValue: From<&'a D>,
{
    preserves::value_deepcopy_via(v, &mut |d| Result::<_, std::convert::Infallible>::Ok(
        IOValue::new(preserves::Embedded::new(IOValue::from(d)))))
        .unwrap().into()
}

/// True iff `e` is a [Error::SyntaxError].
pub fn is_syntax_error(e: &Error) -> bool {
    matches!(e, Error::SyntaxError { .. })
}

pub fn _expect<T>(r: Result<T, ExpectedKind>) -> ReaderResult<T> {
    r.map_err(|e| SyntaxError::Expected(e).at(None))
}

