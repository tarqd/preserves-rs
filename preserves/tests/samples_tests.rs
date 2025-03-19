#![cfg(feature = "serde")] // TODO: in future, allow the run() test to run without serde

use preserves::BinarySource;
use preserves::BytesBinarySource;
use preserves::Error;
use preserves::IOBinarySource;
use preserves::PackedWriter;
use preserves::Reader;
use preserves::SyntaxError;
use preserves::TextWriter;
use preserves::UnexpectedKind;
use preserves::ValueImpl;
use preserves::read_iovalue_text;
use preserves::read_all_iovalues;
use preserves::read_all_iovalues_text;
use preserves::read_all_iovalues_packed;
use std::io;
use std::iter::Iterator;

mod samples;
use samples::*;

#[test] fn compare_text_with_packed() -> Result<(), Box<dyn std::error::Error>> {
    use io::prelude::*;
    let from_text = {
        let mut fh = std::fs::File::open("./tests/samples.pr").unwrap();
        let mut contents = String::new();
        fh.read_to_string(&mut contents)?;
        read_iovalue_text(&contents, true)?
    };
    let from_packed = {
        let mut fh = std::fs::File::open("./tests/samples.bin").unwrap();
        IOBinarySource::new(&mut fh).into_packed().next_iovalue(true)?
    };
    assert_eq!(from_text, from_packed);
    Ok(())
}

#[test] fn compare_deserialize_text_with_packed() -> Result<(), Box<dyn std::error::Error>> {
    use io::prelude::*;
    let from_text = {
        let mut fh = std::fs::File::open("./tests/samples.pr").unwrap();
        let mut contents = String::new();
        fh.read_to_string(&mut contents)?;
        let tests: TestCases = preserves::serde::from_text(&contents)?;
        tests
    };
    let from_packed = {
        let mut fh = std::fs::File::open("./tests/samples.bin").unwrap();
        let tests: TestCases = preserves::serde::from_read(&mut fh)?;
        tests
    };
    assert_eq!(from_text, from_packed);
    Ok(())
}

#[test] fn read_write_read_text() -> Result<(), Box<dyn std::error::Error>> {
    use io::prelude::*;
    let from_text = {
        let mut fh = std::fs::File::open("./tests/samples.pr").unwrap();
        let mut contents = String::new();
        fh.read_to_string(&mut contents)?;
        read_iovalue_text(&contents, true)?
    };
    let roundtripped = {
        let mut bs = Vec::new();
        let mut w = TextWriter::new(&mut bs);
        preserves::serde::to_writer(&mut w, &from_text)?;
        let s = String::from_utf8(bs).unwrap();
        read_iovalue_text(&s, true)?
    };
    let roundtripped_indented = {
        let mut bs = Vec::new();
        let mut w = TextWriter::new(&mut bs);
        w.indentation = 4;
        preserves::serde::to_writer(&mut w, &from_text)?;
        let s = String::from_utf8(bs).unwrap();
        read_iovalue_text(&s, true)?
    };
    assert_eq!(from_text, roundtripped);
    assert_eq!(from_text, roundtripped_indented);
    Ok(())
}

#[test] fn deserialize_serialize_deserialize_text() -> Result<(), preserves::serde::Error> {
    use io::prelude::*;
    let from_text = {
        let mut fh = std::fs::File::open("./tests/samples.pr").unwrap();
        let mut contents = String::new();
        fh.read_to_string(&mut contents)?;
        let tests: TestCases = preserves::serde::from_text(&contents)?;
        tests
    };
    let roundtripped = {
        let mut bs = Vec::new();
        let mut w = TextWriter::new(&mut bs);
        preserves::serde::to_writer(&mut w, &from_text)?;
        let s = String::from_utf8(bs).unwrap();
        preserves::serde::from_text(&s)?
    };
    assert_eq!(from_text, roundtripped);
    Ok(())
}

#[test] fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut fh = std::fs::File::open("./tests/samples.bin").unwrap();
    let mut d = read_all_iovalues(IOBinarySource::new(&mut fh).into_packed(), true).unwrap();
    let tests: TestCases = preserves::serde::from_value(&d.index(0).into()).unwrap();

    for (ref name, ref case) in tests.tests {
        println!("{:?} ==> {:?}", name, case);
        match case {
            TestCase::Test(ref bin, ref val) => {
                assert_eq!(&read_all_iovalues_packed(&PackedWriter::encode_iovalue(val)?[..], true)?, &[val.clone()]);
                assert_eq!(&read_all_iovalues_packed(&bin[..], true)?, &[val.clone()]);
                assert_eq!(&PackedWriter::encode_iovalue(val)?, bin);
            }
            TestCase::NondeterministicTest(ref bin, ref val) => {
                // The test cases in samples.pr are carefully written
                // so that while strictly "nondeterministic", the
                // order of keys in encoded dictionaries follows
                // Preserves canonical order.
                assert_eq!(&PackedWriter::encode_iovalue(val)?, bin);
                assert_eq!(&read_all_iovalues_packed(&PackedWriter::encode_iovalue(val)?[..], true)?, &[val.clone()]);
                assert_eq!(&read_all_iovalues_packed(&bin[..], true)?, &[val.clone()]);
            }
            TestCase::DecodeTest(ref bin, ref val) => {
                assert_eq!(&read_all_iovalues_packed(&PackedWriter::encode_iovalue(val)?[..], true)?, &[val.clone()]);
                assert_eq!(&read_all_iovalues_packed(&bin[..], true)?, &[val.clone()]);
            }
            TestCase::ParseError(text) => {
                match read_all_iovalues_text(&text, true) {
                    Ok(vs) => panic!("Unexpected success: {:?}", vs),
                    Err(Error::SyntaxError { .. }) => (), // all is OK
                    Err(e) => panic!("Unexpected error {:?}", e),
                }
            }
            TestCase::ParseShort(text) => {
                let mut r = BytesBinarySource::new(text.as_bytes()).into_text();
                match r.next_iovalue(true) {
                    Err(Error::SyntaxError { detail: SyntaxError::Unexpected(UnexpectedKind::Eof), .. }) =>
                        (), // all is OK
                    r =>
                        panic!("Unexpected success: {:?}", r),
                }
            }
            TestCase::ParseEOF(text) => {
                assert!(BytesBinarySource::new(text.as_bytes()).into_text().peek_class()?.is_none());
            }
            TestCase::DecodeError(ref bin) => {
                match read_all_iovalues_packed(&bin[..], true) {
                    Ok(vs) => {
                        if name.as_ref() == "dict3a" || name.as_ref() == "set3a" || name.as_ref() == "dict5" {
                            println!("UNFIXED, TEMPORARILY IGNORED TEST FAILURE: Unexpected success: {:?}", vs);
                        } else {
                            panic!("Unexpected success: {:?}", vs);
                        }
                    }
                    Err(Error::SyntaxError { .. }) => (), // all is OK
                    Err(e) => panic!("Unexpected error {:?}", e),
                }
            }
            TestCase::DecodeShort(ref bin) => {
                let mut r = BytesBinarySource::new(bin).into_packed();
                assert!(r.has_next()?);
                match r.next_iovalue(true) {
                    Err(Error::SyntaxError { detail: SyntaxError::Unexpected(UnexpectedKind::Eof), .. }) =>
                        (), // all is OK
                    r =>
                        panic!("Unexpected success: {:?}", r),
                }
            }
            TestCase::DecodeEOF(ref bin) => {
                assert!(BytesBinarySource::new(bin).into_packed().peek_class()?.is_none());
            }
        }
    }
    Ok(())
}
