use preserves2::IOValue;
use preserves2::Value;
use preserves_schema_macros::compile_preserves_schemas;

compile_preserves_schemas!(
    crate::schemas,
    load("<CARGO_MANIFEST_DIR>/../../preserves-path/path.bin"),
    external_module(EntityRef = crate::demo_entity_ref),
);

pub mod demo_entity_ref {
    use preserves2::IOValue;
    pub type Cap = IOValue;
}

preserves_schema::define_language!(language(): Language<IOValue> {
    demo: crate::schemas::Language,
});

fn main() {
    use crate::schemas::path::*;
    use preserves_schema::support2::Parse;
    use preserves_schema::support2::Unparse;

    let f = Filter::Compare {
        op: Box::new(Comparison::Eq),
        literal: Value::new(123),
    };
    let v = f.unparse(language());
    let fv = Filter::parse(language(), &v).unwrap();

    println!("Hello, world! {:?}", v);
    println!("{:?}", fv);
    println!("{:?}", fv == f);
}
