use preserves_schema_macros::compile_preserves_schemas;

compile_preserves_schemas!(
    crate::path_tests::schemas,
    load("<CARGO_MANIFEST_DIR>/../preserves-path/path.bin"),
);

#[test]
fn main() {
    use crate::path_tests::schemas::path::*;
    use preserves::IOValue;
    use preserves::Value;
    use preserves_schema::support::Parse;
    use preserves_schema::support::Unparse;

    let f = Filter::Compare {
        op: Comparison::Eq,
        literal: Value::new(123),
    };
    let v = IOValue::from(f.unparse());
    let f2 = Filter::parse(&v).unwrap();
    let v2 = "<compare eq 123>".parse::<IOValue>().unwrap();

    println!("Hello, world! {:?}", v);
    println!("{:?}", f2);

    assert_eq!(f2, f);
    assert_eq!(v2, v);
}
