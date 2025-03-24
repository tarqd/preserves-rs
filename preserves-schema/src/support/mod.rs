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
use preserves::Value;

/// Every [language][crate::define_language] implements [ValueCodec] as a marker trait.
pub trait ValueCodec {} // marker trait
impl ValueCodec for () {}

/// Implementors of [Parse] can produce instances of themselves from a [Value].
/// All Schema-compiler-produced types implement [Parse].
pub trait Parse<D: Domain>: Sized {
    /// Decode the given `value` to produce an instance of [Self].
    fn parse(value: &Value<D>) -> ReaderResult<Self>;
}

impl<D: Domain> Parse<D> for Value<D> {
    fn parse(value: &Value<D>) -> ReaderResult<Self> {
        Ok(value.clone())
    }
}

/// Implementors of [Unparse] can convert themselves into a [Value].
/// All Schema-compiler-produced types implement [Unparse].
pub trait Unparse<D: Domain> {
    /// Encode `self` into a [Value].
    fn unparse(&self) -> Value<D>;
}

impl<D: Domain> Unparse<D> for Value<D> {
    fn unparse(&self) -> Value<D> {
        self.clone()
    }
}

/// Implementors of [Deserialize] can produce instances of themselves from a [Reader].
/// All Schema-compiler-produced types implement [Deserialize].
pub trait Deserialize<D: Domain>
where
    Self: Sized,
{
    fn deserialize<
        'de,
        R: Reader<'de> + ?Sized,
        Dec: preserves::DomainDecode<D>
    >(r: &mut R, dec: &mut Dec) -> ReaderResult<Self>;
}

/// True iff `e` is a [Error::SyntaxError].
pub fn is_syntax_error(e: &Error) -> bool {
    matches!(e, Error::SyntaxError { .. })
}

pub fn _expect<T>(r: Result<T, ExpectedKind>) -> ReaderResult<T> {
    r.map_err(|e| SyntaxError::Expected(e).at(None))
}

