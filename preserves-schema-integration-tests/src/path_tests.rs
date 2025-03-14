use preserves2::IOValue;
use preserves_schema_macros::compile_preserves_schemas;

compile_preserves_schemas!(
    crate::path_tests::schemas,
    load("<CARGO_MANIFEST_DIR>/../preserves-path/path.bin"),
);

preserves_schema::define_language!(language(): Language<IOValue> {
    path: crate::path_tests::schemas::Language,
});

#[test]
fn main() {
    use crate::path_tests::schemas::path::*;
    use preserves2::Value;
    use preserves_schema::support2::Parse;
    use preserves_schema::support2::Unparse;

    let f = Filter::Compare {
        op: Box::new(Comparison::Eq),
        literal: Value::new(123),
    };
    let v = f.unparse(language());
    let f2 = Filter::parse(language(), &v).unwrap();
    let v2 = "<compare eq 123>".parse::<Value<IOValue>>().unwrap();

    println!("Hello, world! {:?}", v);
    println!("{:?}", f2);

    assert_eq!(f2, f);
    assert_eq!(v2, v);
}
