use std::convert::From;
use std::io;

use crate::signed_integer::OutOfRange;

#[derive(Debug)]
pub enum Error {
    Preserves(crate::Error),
    Message(String),
    InvalidUnicodeScalar(u32),
    CannotDeserializeAny,
    ExpectedOption,
    ExpectedUnicodeScalar,
}

impl From<crate::Error> for Error {
    fn from(e: crate::Error) -> Self {
        Error::Preserves(e)
    }
}

impl From<crate::ExpectedKind> for Error {
    fn from(k: crate::ExpectedKind) -> Self {
        crate::Error::Expected(k).into()
    }
}

impl From<OutOfRange> for Error {
    fn from(o: OutOfRange) -> Self {
        crate::Error::from(o).into()
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Preserves(e.into())
    }
}

impl From<Error> for io::Error {
    fn from(e: Error) -> Self {
        match e {
            Error::Preserves(p) => p.into(),
            Error::Message(str) => io::Error::new(io::ErrorKind::Other, str),
            _ => io::Error::new(io::ErrorKind::Other, e),
        }
    }
}

impl serde::ser::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self::Message(msg.to_string())
    }
}

impl serde::de::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self::Message(msg.to_string())
    }
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
