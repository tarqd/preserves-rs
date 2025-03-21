use num_bigint::BigInt;
use crate::signed_integer::OutOfRange;
use std::convert::From;
use std::io;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    SyntaxError {
        position: Option<usize>,
        detail: SyntaxError,
    },
}

#[derive(Debug)]
pub enum SyntaxError {
    UnsupportedFormat,
    NumberOutOfRange(BigInt),
    Message(String),
    Expected(ExpectedKind),
    Unexpected(UnexpectedKind),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExpectedKind {
    Boolean,
    Double,

    SignedIntegerI128,
    SignedIntegerU128,
    SignedInteger,
    String,
    ByteString,
    Symbol,

    Record,
    SimpleRecord(String),
    Sequence,
    Set,
    Dictionary,

    Embedded,

    Annotation,

    Value,
    CloseDelimiter,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UnexpectedKind {
    Eof,
    CloseDelimiter,
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(i) => i.fmt(f),
            Error::SyntaxError { position, detail } =>
                write!(f, "position {}: {:?}",
                       match position {
                           Some(p) => p.to_string(),
                           None => "??".to_string(),
                       },
                       detail),
        }
    }
}

impl std::fmt::Display for ExpectedKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Expected {:?}", self)
    }
}

impl Error {
    pub fn is_eof(&self) -> bool {
        match self {
            Error::Io(i) if i.kind() == io::ErrorKind::UnexpectedEof => true,
            Error::Io(_) => false,
            Error::SyntaxError { position: _, detail } => detail.is_eof(),
        }
    }
}

impl SyntaxError {
    pub fn at(self, position: Option<usize>) -> Error {
        Error::SyntaxError { position, detail: self }
    }

    pub fn new(position: Option<usize>, s: &str) -> Error {
        SyntaxError::Message(s.to_string()).at(position)
    }

    pub fn is_eof(&self) -> bool {
        matches!(self, SyntaxError::Unexpected(UnexpectedKind::Eof))
    }

    pub fn eof() -> Self {
        SyntaxError::Unexpected(UnexpectedKind::Eof)
    }

    pub fn from_range_check<T>(r: Result<Result<T, OutOfRange>, ExpectedKind>) -> Result<T, Self> {
        match r {
            Ok(Ok(t)) => Ok(t),
            Ok(Err(n)) => Err(SyntaxError::NumberOutOfRange(n.0)),
            Err(k) => Err(SyntaxError::Expected(k)),
        }
    }
}

impl std::error::Error for Error {}
impl std::error::Error for ExpectedKind {}
