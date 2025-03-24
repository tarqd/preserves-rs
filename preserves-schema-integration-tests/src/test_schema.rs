#![allow(unused)]

use preserves::BinarySource;
use preserves::Error;
use preserves::IOValue;
use preserves::IOValueDomainDecode;
use preserves::IOValueReader;
use preserves::ReaderResult;
use preserves::Symbol;
use preserves::SyntaxError;
use preserves::Value;
use preserves_schema::support::Deserialize;
use preserves_schema::support::Parse;
use preserves_schema::support::Unparse;
use preserves_schema::support::unparse;
use preserves_schema::support::unparse_iovalue;

mod schemas {
    include!(concat!(env!("OUT_DIR"), "/src/test_schema/schemas/mod.rs"));
}

use schemas::test_schema::*;

fn expect_parse<
    'a,
    T: Parse<IOValue> + Deserialize<IOValue> + std::fmt::Debug + std::cmp::PartialEq,
>(
    input: &str,
    expected: ReaderResult<T>,
) {
    let text_value = input.parse::<IOValue>().expect("Did not parse as Preserves");

    let cmp_result = move |description: String, r: ReaderResult<T>| {
        match r {
            Ok(actual) => match &expected {
                Ok(expected) => assert_eq!(&actual, expected),
                Err(e) => panic!("{}: succeeded ({:?}) but was expected to fail ({:?})",
                                 description,
                                 actual,
                                 e),
            },
            Err(actual) => match &expected {
                Ok(v) => panic!("{}: failed ({:?}) but was expected to succeed ({:?})",
                                description,
                                actual,
                                v),
                Err(expected) => match (&actual, expected) {
                    (Error::SyntaxError { .. }, Error::SyntaxError { .. }) => (),
                    _ => {
                        let rendered_actual = format!("{:?}", actual);
                        let rendered_expected = format!("{:?}", expected);
                        if rendered_actual != rendered_expected {
                            panic!("{}: actual {:?} != expected {:?}",
                                   description,
                                   rendered_actual,
                                   rendered_expected);
                        }
                    }
                },
            }
        };
    };

    cmp_result(format!("Parse of text value {:?}", input),
               T::parse((&text_value).into()));

    let binary = preserves::PackedWriter::encode_iovalue(&text_value).expect("Did not encode to binary");
    let binary_value = preserves::ViewValueReader::read_iovalue_packed(&binary, true)
        .expect("Did not decode as view from binary");
    assert_eq!(binary_value, text_value);
    let binary_value2 = preserves::TreeValueReader::read_iovalue_packed(&binary, true)
        .expect("Did not decode as tree from binary");
    assert_eq!(binary_value2, text_value);

    cmp_result(format!("Read of binary {:?} from text {:?}", binary, input),
               T::deserialize(&mut preserves::BytesBinarySource::new(&binary).into_packed(),
                              &mut IOValueDomainDecode));
    cmp_result(format!("Read of text {:?}", input),
               T::deserialize(&mut preserves::BytesBinarySource::new(input.as_bytes()).into_text(),
                              &mut IOValueDomainDecode));
}

#[test]
fn test_short_read_reporting() {
    let input = b"\xb4";
    let mut r = preserves::BytesBinarySource::new(input).into_packed();
    let e = ListOfInts2::deserialize(&mut r, &mut IOValueDomainDecode);
    assert!(matches!(e, Err(Error::SyntaxError {
        position: _,
        detail: SyntaxError::Unexpected(preserves::UnexpectedKind::Eof) })));
}

#[test]
fn alternation_prefix_matching() {
    expect_parse("<a 1 2 3 4 5>", Ok(AlternationPrefixMatching::More { n: 1.into(), b: 2.into(), c: 3.into(), ds: vec![4.into(), 5.into()] }));
    expect_parse("<a 1 2 3>", Ok(AlternationPrefixMatching::More { n: 1.into(), b: 2.into(), c: 3.into(), ds: vec![] }));
    expect_parse("<a 1 2>", Ok(AlternationPrefixMatching::Two { n: 1.into(), m: 2.into() }));
    expect_parse("<a 1>", Ok(AlternationPrefixMatching::One { n: 1.into() }));
    expect_parse("<a>", Ok(AlternationPrefixMatching::Zero));

    expect_parse("<a 1 viewed-as-an-extension-of-one>", Ok(AlternationPrefixMatching::One { n: 1.into() }));
    expect_parse("<x>", Ok(AlternationPrefixMatching::Bad("<x>".parse::<IOValue>().unwrap().into())));
}

#[test]
fn tuple_matching() {
    expect_parse::<Tuple>("[]", Err(SyntaxError::new(None, "test-schema.Tuple")));
    expect_parse::<Tuple>("[1.2]", Err(SyntaxError::new(None, "test-schema.Tuple")));
    expect_parse("[1.2, 3.4]", Ok(Tuple { x: (1.2).into(), y: (3.4).into() }));
    expect_parse("[1.2, 3.4, 5.6]", Ok(Tuple { x: (1.2).into(), y: (3.4).into() }));
}

#[test]
fn tuple_prefix_matching() {
    expect_parse::<TuplePrefix>("[]", Err(SyntaxError::new(None, "test-schema.TuplePrefix")));
    expect_parse::<TuplePrefix>("[1.2]", Err(SyntaxError::new(None, "test-schema.TuplePrefix")));
    expect_parse("[1.2, 3.4]", Ok(TuplePrefix { x: (1.2).into(), y: (3.4).into(), zs: vec![] }));
    expect_parse("[1.2, 3.4, 5.6]", Ok(TuplePrefix { x: (1.2).into(), y: (3.4).into(), zs: vec![(5.6).into()] }));
}

#[test]
fn all_atoms_matching() {
    expect_parse("<a-record #t 3.4 123 \"hi\" #\"hi\" hi>", Ok(AllAtoms {
        bool: true,
        double: (3.4).into(),
        signed_integer: 123.into(),
        string: "hi".into(),
        bytes: b"hi".into(),
        symbol: "hi".into(),
    }));
}

#[test]
fn merge_matching1() {
    expect_parse("{ a: 1, b: \"hi\", c: #f, d: 3.4 }", Ok(Merge {
        ab: Ab { a: 1.into(), b: "hi".into() },
        cd: Cd { c: false, d: (3.4).into() },
    }));
}

#[test]
fn merge_matching2() {
    expect_parse::<Merge>(
        "{ a: 1, b: \"hi\", c: #f, d: zot }",
        Err(SyntaxError::new(None, "preserves::error::ExpectedKind")));
}

#[test]
fn merge_matching3() {
    expect_parse::<Merge>(
        "{ a: 1, b: \"hi\", c: #f }",
        Err(SyntaxError::new(None, "test-schema.CD")));
}

#[test]
fn merge_matching4() {
    expect_parse::<Merge>(
        "{ a: 1, c: #f, d: 3.4 }",
        Err(SyntaxError::new(None, "test-schema.AB")));
}

#[test]
fn set_matching() {
    expect_parse("#{}", Ok(Set(Default::default())));
    expect_parse("#{1}", Ok(Set(vec![1.into()].into_iter().collect())));
    expect_parse::<Set>("#{a}", Err(SyntaxError::new(None, "test-schema.Set")));
    expect_parse("#{1 2 3}", Ok(Set(vec![3.into(), 2.into(), 1.into()].into_iter().collect())));
    expect_parse::<Set>("[1 2 3]", Err(SyntaxError::new(None, "preserves::error::ExpectedKind")));
}

#[test]
fn set_of_list_matching() {
    expect_parse("#{}", Ok(SetOfList(Default::default())));
    expect_parse("#{[1]}", Ok(SetOfList(vec![vec![1.into()]].into_iter().collect())));
    expect_parse("#{[1 2] [3]}", Ok(SetOfList(vec![vec![3.into()], vec![1.into(), 2.into()]].into_iter().collect())));
    expect_parse::<SetOfList>("[[1 2] [3]]", Err(SyntaxError::new(None, "preserves::error::ExpectedKind")));
}

#[test]
fn set_of_tuple_prefix_matching() {
    expect_parse("#{}", Ok(SetOfTuplePrefix(Default::default())));
    expect_parse("#{[\"hi\" 1]}", Ok(SetOfTuplePrefix(vec![StringAndInts { s: "hi".into(), ints: vec![1.into()] }].into_iter().collect())));
    expect_parse("#{[\"a\" 1 2] [\"b\" 3]}", Ok(SetOfTuplePrefix(vec![
        StringAndInts { s: "a".into(), ints: vec![1.into(), 2.into()] },
        StringAndInts { s: "b".into(), ints: vec![3.into()] },
    ].into_iter().collect())));
    expect_parse::<SetOfTuplePrefix>("#{[\"a\" 1 2] [b 3]}", Err(SyntaxError::new(None, "preserves::error::ExpectedKind")));
}

#[test]
fn record_of_string_and_ints_matching() {
    expect_parse("<r \"hi\" 1 2 3>", Ok(RecordOfStringAndInts {
        s: "hi".into(),
        ints: vec![1.into(), 2.into(), 3.into()],
    }));
    expect_parse("<r \"hi\">", Ok(RecordOfStringAndInts {
        s: "hi".into(),
        ints: vec![],
    }));
    expect_parse::<RecordOfStringAndInts>(
        "<r \"hi\" 1 2.0 3>",
        Err(SyntaxError::new(None, "preserves::error::ExpectedKind")));
}

#[test]
#[ignore] // because known bug
fn another_record_of_string_and_ints_matching1() {
    // KNOWN BUG: this fails on the binary and text `deserialize` calls, but not on the `parse` call.
    expect_parse("<r \"hi\" 1 2 3>", Ok(AnotherRecordOfStringAndInts {
        v: StringAndInts {
            s: "hi".into(),
            ints: vec![1.into(), 2.into(), 3.into()],
        }
    }));
}

#[test]
#[ignore] // because known bug
fn another_record_of_string_and_ints_matching2() {
    // KNOWN BUG: this fails on the binary and text `deserialize` calls, but not on the `parse` call.
    expect_parse("<r \"hi\">", Ok(AnotherRecordOfStringAndInts {
        v: StringAndInts {
            s: "hi".into(),
            ints: vec![],
        }
    }));
}

#[test]
fn another_record_of_string_and_ints_matching3() {
    expect_parse::<AnotherRecordOfStringAndInts>(
        "<r \"hi\" 1 2.0 3>",
        Err(SyntaxError::new(None, "preserves::error::ExpectedKind")));
}

#[test]
fn ref_alternation_matching() {
    expect_parse("{ a: 1, b: \"hi\" }", Ok(RefAlternation::Ab(Ab {
        a: 1.into(),
        b: "hi".into(),
    })));
    expect_parse("{ c: #t, d: 5.6 }", Ok(RefAlternation::Cd(Cd {
        c: true,
        d: (5.6).into(),
    })));
    expect_parse::<RefAlternation>(
        "{ a: 1, c: #t }",
        Err(SyntaxError::new(None, "test-schema.RefAlternation")));
}

#[test]
fn literal_atoms_matching() {
    expect_parse("#t", Ok(LiteralBool));
    expect_parse::<LiteralDouble>("1.2", Err(SyntaxError::new(None, "test-schema.LiteralDouble")));
    expect_parse("3.14159", Ok(LiteralDouble));
    expect_parse::<LiteralInt>("4", Err(SyntaxError::new(None, "test-schema.LiteralInt")));
    expect_parse("3", Ok(LiteralInt));
    expect_parse("\"hello\"", Ok(LiteralString));
    expect_parse("#\"hello\"", Ok(LiteralBytes));
    expect_parse("hello", Ok(LiteralSymbol));
    expect_parse("#:123", Ok(AnEmbedded(IOValue::new(123))));
}

#[test]
fn literal_record1_matching1() {
    expect_parse("<a b c>", Ok(LiteralRecord1));
}

#[test]
fn literal_record1_matching2() {
    expect_parse("<a b c d e>", Ok(LiteralRecord1));
}

#[test]
fn literal_record1_matching3() {
    expect_parse::<LiteralRecord1>("<a b>", Err(SyntaxError::new(None, "test-schema.LiteralRecord1")));
}

#[test]
fn literal_record2_matching1() {
    expect_parse("<a b c>", Ok(LiteralRecord2));
}

#[test]
fn literal_record2_matching2() {
    expect_parse::<LiteralRecord2>("<a b c d e>", Err(SyntaxError::new(None, "test-schema.LiteralRecord2")));
}

#[test]
fn literal_record2_matching3() {
    expect_parse::<LiteralRecord2>("<a b>", Err(SyntaxError::new(None, "test-schema.LiteralRecord2")));
}

#[test]
fn literal_dictionary1_matching1() {
    expect_parse("{a: b 123: [456.789, [[#t]]]}", Ok(LiteralDictionary1 { a: () }));
}

#[test]
fn literal_dictionary1_matching2() {
    expect_parse("{a: b 123: [456.789, [[#t]]] e: f}", Ok(LiteralDictionary1 { a: () }));
}

#[test]
fn literal_dictionary1_matching3() {
    expect_parse::<LiteralDictionary1>("{a: b}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary1")));
}

#[test]
fn literal_dictionary1_matching4() {
    expect_parse::<LiteralDictionary1>("{a: b, 123: [456.789]}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary1")));
}

#[test]
fn literal_dictionary1_matching5() {
    expect_parse::<LiteralDictionary1>("{a: b, 123: [456.789, [[#t]], extra]}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary1")));
}

#[test]
fn literal_dictionary2_matching1() {
    expect_parse("{a: b 123: [456.789, [[#t]]]}", Ok(LiteralDictionary2 { a: (), c: LiteralDictionary2Aux }));
}

#[test]
fn literal_dictionary2_matching2() {
    expect_parse("{a: b 123: [456.789, [[#t]]] e: f}", Ok(LiteralDictionary2 { a: (), c: LiteralDictionary2Aux }));
}

#[test]
fn literal_dictionary2_matching3() {
    expect_parse::<LiteralDictionary2>("{a: b}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary2")));
}

#[test]
fn literal_dictionary2_matching4() {
    expect_parse::<LiteralDictionary2>("{a: b, 123: [456.789]}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary2")));
}

#[test]
fn literal_dictionary2_matching5() {
    expect_parse("{a: b 123: [456.789, [[#t]], extra]}", Ok(LiteralDictionary2 { a: (), c: LiteralDictionary2Aux }));
}

#[test]
fn literal_dictionary3_matching1() {
    expect_parse("{a: b 123: [456.789, [[#t]]]}", Ok(LiteralDictionary3));
}

#[test]
fn literal_dictionary3_matching2() {
    expect_parse::<LiteralDictionary3>("{a: b 123: [456.789, [[#t]]] e: f}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary3")));
}

#[test]
fn literal_dictionary3_matching3() {
    expect_parse::<LiteralDictionary3>("{a: b}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary3")));
}

#[test]
fn literal_dictionary3_matching4() {
    expect_parse::<LiteralDictionary3>("{a: b, 123: [456.789]}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary3")));
}

#[test]
fn literal_dictionary3_matching5() {
    expect_parse::<LiteralDictionary3>("{a: b 123: [456.789, [[#t]], extra]}", Err(SyntaxError::new(None, "test-schema.LiteralDictionary3")));
}

#[test]
fn literal_set_matching() {
    expect_parse("#{1 2}}", Ok(LiteralSet));
    expect_parse::<LiteralSet>("#{1 2 3}", Err(SyntaxError::new(None, "test-schema.LiteralSet")));
    expect_parse::<LiteralSet>("#{1}", Err(SyntaxError::new(None, "test-schema.LiteralSet")));
    expect_parse::<LiteralSet>("#{}", Err(SyntaxError::new(None, "test-schema.LiteralSet")));
}

#[test]
fn literal_sequence1_matching() {
    expect_parse::<LiteralSequence1>("[1]", Err(SyntaxError::new(None, "test-schema.LiteralSequence1")));
    expect_parse("[1 2]", Ok(LiteralSequence1));
    expect_parse("[1 2 3]", Ok(LiteralSequence1));
}

#[test]
fn literal_sequence2_matching() {
    expect_parse::<LiteralSequence2>("[1]", Err(SyntaxError::new(None, "test-schema.LiteralSequence2")));
    expect_parse("[1 2]", Ok(LiteralSequence2));
    expect_parse::<LiteralSequence2>("[1 2 3]", Err(SyntaxError::new(None, "test-schema.LiteralSequence2")));
}

#[test]
fn list_of_ints_matching() {
    expect_parse("[1 [2 [3 []]]]", Ok(ListOfInts::Cons {
        value: 1.into(),
        more: Box::new(ListOfInts::Cons {
            value: 2.into(),
            more: Box::new(ListOfInts::Cons {
                value: 3.into(),
                more: Box::new(ListOfInts::Nil),
            }),
        }),
    }));
    expect_parse("[x [2 [3 []]]]", Ok(ListOfInts::Nil)); // extensibility!
    expect_parse::<ListOfInts>("x", Err(SyntaxError::new(None, "test-schema.ListOfInts")));
}

#[test]
fn list_of_ints2_matching() {
    expect_parse("<cons 1 <cons 2 <cons 3 <nil>>>>", Ok(ListOfInts2::Cons {
        value: 1.into(),
        more: Box::new(ListOfInts2::Cons {
            value: 2.into(),
            more: Box::new(ListOfInts2::Cons {
                value: 3.into(),
                more: Box::new(ListOfInts2::Nil),
            }),
        }),
    }));
    expect_parse("<nil x [2 [3 []]]>", Ok(ListOfInts2::Nil)); // extensibility!
    expect_parse::<ListOfInts2>("x", Err(SyntaxError::new(None, "test-schema.ListOfInts2")));
}

#[test]
fn any_x_matching() {
    let e = |s: &str| SyntaxError::new(None, &format!("test-schema.{}", s));
    for (i, input) in vec!["#t", "123.45", "99", "\"hi\"", "#[ffff]", "xyz"].iter().enumerate() {
        expect_parse(input, if i == 0 { Ok(AnyBool(true)) } else { Err(e("AnyBool")) });
        expect_parse(input, if i == 1 { Ok(AnyDouble(123.45.into())) } else { Err(e("AnyDouble")) });
        expect_parse(input, if i == 2 { Ok(AnyInt(99.into())) } else { Err(e("AnyInt")) });
        expect_parse(input, if i == 3 { Ok(AnyString("hi".to_string())) } else { Err(e("AnyString")) });
        expect_parse(input, if i == 4 { Ok(AnyBytes(vec![125, 247, 223])) } else { Err(e("AnyBytes")) });
        expect_parse(input, if i == 5 { Ok(AnySymbol("xyz".to_string())) } else { Err(e("AnySymbol")) });
    }
}

#[test]
fn record_with_int_label_matching() {
    expect_parse("<1 2 #t []>", Ok(RecordWithIntLabel {
        label: 1.into(),
        fields: vec![Value::new(2), Value::new(true), Value::new(Vec::<IOValue>::new())],
    }));
}

#[test]
fn any_dictionary_matching() {
    let input = "{a: 1}";
    let d = input.parse::<IOValue>().unwrap();
    let v = IOValue::new(vec![(IOValue::new(Symbol::new("a")), IOValue::new(1))]
                         .into_iter().collect::<preserves::Map<_,_>>());
    assert_eq!(&d, &v);
    expect_parse(input, Ok(AnyDictionary));
    let p = AnyDictionary::parse((&d).into()).unwrap();
    assert_ne!(&p.unparse(), d.value());
    assert_eq!(format!("{:?}", (&p as &dyn Unparse<IOValue>).unparse()), "{}");
    assert_eq!(format!("{:?}", unparse::<IOValue, _>(&p)), "{}");
    assert_eq!(format!("{:?}", unparse_iovalue(&p)), "{}");
}

#[test]
fn any_list_matching() {
    let input = "[a, 1]";
    let d = input.parse::<IOValue>().unwrap();
    let v = IOValue::new(vec![IOValue::new(Symbol::new("a")), IOValue::new(1)]);
    assert_eq!(&d, &v);
    expect_parse(input, Ok(AnyList));
    let p = AnyList::parse((&d).into()).unwrap();
    assert_ne!(&p.unparse(), d.value());
    assert_eq!(format!("{:?}", (&p as &dyn Unparse<IOValue>).unparse()), "[]");
    assert_eq!(format!("{:?}", unparse::<IOValue, _>(&p)), "[]");
    assert_eq!(format!("{:?}", unparse_iovalue(&p)), "[]");
}

#[test]
fn any_record_matching() {
    let input = "<a 1>";
    let d = input.parse::<IOValue>().unwrap();
    let v = IOValue::new(preserves::Record::new(Value::new(Symbol::new("a")), vec![Value::new(1)]));
    assert_eq!(&d, &v);
    expect_parse(input, Ok(AnyRecord { label: Value::new(Symbol::new("a")) }));
    let p = AnyRecord::parse((&d).into()).unwrap();
    assert_ne!(&p.unparse(), d.value());
    assert_eq!(format!("{:?}", (&p as &dyn Unparse<IOValue>).unparse()), "<a>");
    assert_eq!(format!("{:?}", unparse::<IOValue, _>(&p)), "<a>");
    assert_eq!(format!("{:?}", unparse_iovalue(&p)), "<a>");
}

#[test]
fn anyish_set_matching() {
    expect_parse("#{}", Ok(AnyishSet(preserves::Set::new())));
    expect_parse("#{hi 1.23}", Ok(AnyishSet(preserves::Set::from([
        Value::new(Symbol::new("hi")),
        Value::new(preserves::Double(1.23))]))));
}

#[test]
fn anyish_record_matching() {
    let input = "<a 1 2>";
    let d = input.parse::<IOValue>().unwrap();
    let v = IOValue::new(preserves::Record::new(
        Value::new(Symbol::new("a")),
        vec![Value::new(1), Value::new(2)]));
    assert_eq!(&d, &v);
    expect_parse(input, Ok(AnyishRecord {
        label: Value::new(Symbol::new("a")),
        fields: vec![Value::new(1), Value::new(2)],
    }));
    let p = AnyishRecord::parse((&d).into()).unwrap();
    assert_eq!(&p.unparse(), d.value());
    assert_eq!(format!("{:?}", p.unparse()), "<a 1 2>");
}

#[test]
fn list_of_ints3_matching() {
    expect_parse("[1 [2 [3 []]]]", Ok(ListOfInts3::Cons {
        value: 1.into(),
        more: Box::new(ListOfInts3::Cons {
            value: 2.into(),
            more: Box::new(ListOfInts3::Cons {
                value: 3.into(),
                more: Box::new(ListOfInts3::Nil),
            }),
        }),
    }));
    expect_parse::<ListOfInts3>("[x [2 [3 []]]]", Err(SyntaxError::new(None, "test-schema.ListOfInts")));
    // ^ deliberate non-extensibility!
    expect_parse::<ListOfInts3>("x", Err(SyntaxError::new(None, "test-schema.ListOfInts")));
}
