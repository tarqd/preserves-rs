use std::default::Default;

use preserves2::IOValue;

#[cfg(test)]
use preserves2::BinarySource;
#[cfg(test)]
use preserves2::Error;
#[cfg(test)]
use preserves2::ReaderResult;
#[cfg(test)]
use preserves2::SyntaxError;
#[cfg(test)]
use preserves2::IOValueReader;
#[cfg(test)]
use preserves_schema::support2::Deserialize;
#[cfg(test)]
use preserves_schema::support2::Parse;

mod schemas {
    include!(concat!(env!("OUT_DIR"), "/src/test_schema/schemas/mod.rs"));
}

preserves_schema::define_language!(language(): Language<IOValue> {
    test: crate::test_schema::schemas::Language,
});

#[cfg(test)]
use schemas::test_schema::*;

#[cfg(test)]
fn expect_parse<
    'a,
    T: Parse<&'a Language<IOValue>, IOValue> +
        Deserialize +
        std::fmt::Debug +
        std::cmp::PartialEq,
>(
    input: &str,
    expected: ReaderResult<T>,
) {
    expect_parse_1(input, expected, true, true, true)
}

#[cfg(test)]
fn expect_parse_1<
    'a,
    T: Parse<&'a Language<IOValue>, IOValue> +
        Deserialize +
        std::fmt::Debug +
        std::cmp::PartialEq,
>(
    input: &str,
    expected: ReaderResult<T>,
    ok_parse: bool,
    ok_deserialize_binary: bool,
    ok_deserialize_text: bool,
) {
    let text_value = input.parse::<IOValue>().expect("Did not parse as Preserves");

    let cmp_result = move |description: String, r: ReaderResult<T>, should_be_ok| {
        match r {
            Ok(actual) => match &expected {
                Ok(expected) => if should_be_ok {
                    assert_eq!(&actual, expected)
                } else {
                    assert_ne!(&actual, expected)
                },
                Err(e) => if should_be_ok {
                    panic!("{}: succeeded ({:?}) but was expected to fail ({:?})",
                           description,
                           actual,
                           e)
                } else {
                }
            },
            Err(actual) => match &expected {
                Ok(v) => if should_be_ok {
                    panic!("{}: failed ({:?}) but was expected to succeed ({:?})",
                           description,
                           actual,
                           v)
                } else {
                },
                Err(expected) => match (&actual, expected) {
                    (Error::SyntaxError { .. }, Error::SyntaxError { .. }) => if should_be_ok {
                        ()
                    } else {
                        panic!("{}: Unexpected pass", description)
                    },
                    _ => {
                        let rendered_actual = format!("{:?}", actual);
                        let rendered_expected = format!("{:?}", expected);
                        if should_be_ok {
                            if rendered_actual != rendered_expected {
                                panic!("{}: actual {:?} != expected {:?}",
                                       description,
                                       rendered_actual,
                                       rendered_expected);
                            }
                        } else {
                            if rendered_actual == rendered_expected {
                                panic!("{}: Unexpected pass", description);
                            }
                        }
                    }
                },
            }
        };
    };

    cmp_result(format!("Parse of text value {:?}", input),
               T::parse(language(), (&text_value).into()),
               ok_parse);

    let binary = preserves2::PackedWriter::encode(&text_value).expect("Did not encode to binary");
    let binary_value = preserves2::ViewValueReader::read_iovalue_from_bytes(&binary)
        .expect("Did not decode as view from binary");
    assert_eq!(binary_value, text_value);
    let binary_value2 = preserves2::TreeValueReader::read_iovalue_from_bytes(&binary)
        .expect("Did not decode as tree from binary");
    assert_eq!(binary_value2, text_value);

    cmp_result(format!("Read of binary {:?} from text {:?}", binary, input),
               T::deserialize(&mut preserves2::BytesBinarySource::new(&binary).into_packed()),
               ok_deserialize_binary);
    cmp_result(format!("Read of text {:?}", input),
               T::deserialize(&mut preserves2::BytesBinarySource::new(input.as_bytes()).into_text()),
               ok_deserialize_text);
}

#[test]
fn alternation_prefix_matching() {
    expect_parse("<a 1 2 3 4 5>", Ok(AlternationPrefixMatching::More { n: 1.into(), b: 2.into(), c: 3.into(), ds: vec![4.into(), 5.into()] }));
    expect_parse("<a 1 2 3>", Ok(AlternationPrefixMatching::More { n: 1.into(), b: 2.into(), c: 3.into(), ds: vec![] }));
    expect_parse("<a 1 2>", Ok(AlternationPrefixMatching::Two { n: 1.into(), m: 2.into() }));
    expect_parse("<a 1>", Ok(AlternationPrefixMatching::One { n: 1.into() }));
    expect_parse("<a>", Ok(AlternationPrefixMatching::Zero));

    expect_parse("<a 1 viewed-as-an-extension-of-one>", Ok(AlternationPrefixMatching::One { n: 1.into() }));
    expect_parse("<x>", Ok(AlternationPrefixMatching::Bad("<x>".parse().unwrap())));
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
        Err(SyntaxError::new(None, "preserves2::error::ExpectedKind")));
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
    expect_parse("#{1 2 3}", Ok(Set(vec![3.into(), 2.into(), 1.into()].into_iter().collect())));
    expect_parse::<Set>("[1 2 3]", Err(SyntaxError::new(None, "preserves2::error::ExpectedKind")));
}

#[test]
fn set_of_list_matching() {
    expect_parse("#{}", Ok(SetOfList(Default::default())));
    expect_parse("#{[1]}", Ok(SetOfList(vec![vec![1.into()]].into_iter().collect())));
    expect_parse("#{[1 2] [3]}", Ok(SetOfList(vec![vec![3.into()], vec![1.into(), 2.into()]].into_iter().collect())));
    expect_parse::<SetOfList>("[[1 2] [3]]", Err(SyntaxError::new(None, "preserves2::error::ExpectedKind")));
}

#[test]
fn set_of_tuple_prefix_matching() {
    expect_parse("#{}", Ok(SetOfTuplePrefix(Default::default())));
    expect_parse("#{[\"hi\" 1]}", Ok(SetOfTuplePrefix(vec![StringAndInts { s: "hi".into(), ints: vec![1.into()] }].into_iter().collect())));
    expect_parse("#{[\"a\" 1 2] [\"b\" 3]}", Ok(SetOfTuplePrefix(vec![
        StringAndInts { s: "a".into(), ints: vec![1.into(), 2.into()] },
        StringAndInts { s: "b".into(), ints: vec![3.into()] },
    ].into_iter().collect())));
    expect_parse::<SetOfTuplePrefix>("#{[\"a\" 1 2] [b 3]}", Err(SyntaxError::new(None, "preserves2::error::ExpectedKind")));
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
        Err(SyntaxError::new(None, "preserves2::error::ExpectedKind")));
}

#[test]
fn another_record_of_string_and_ints_matching1() {
    expect_parse_1("<r \"hi\" 1 2 3>", Ok(AnotherRecordOfStringAndInts {
        v: StringAndInts {
            s: "hi".into(),
            ints: vec![1.into(), 2.into(), 3.into()],
        }
    }), true, false, false);
}

#[test]
fn another_record_of_string_and_ints_matching2() {
    expect_parse_1("<r \"hi\">", Ok(AnotherRecordOfStringAndInts {
        v: StringAndInts {
            s: "hi".into(),
            ints: vec![],
        }
    }), true, false, false);
}

#[test]
fn another_record_of_string_and_ints_matching3() {
    expect_parse::<AnotherRecordOfStringAndInts>(
        "<r \"hi\" 1 2.0 3>",
        Err(SyntaxError::new(None, "preserves2::error::ExpectedKind")));
}

#[test]
fn ref_alternation_matching() {
    expect_parse("{ a: 1, b: \"hi\" }", Ok(RefAlternation::Ab(Box::new(Ab {
        a: 1.into(),
        b: "hi".into(),
    }))));
    expect_parse("{ c: #t, d: 5.6 }", Ok(RefAlternation::Cd(Box::new(Cd {
        c: true,
        d: (5.6).into(),
    }))));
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
