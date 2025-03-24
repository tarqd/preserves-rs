#![doc = concat!(
    include_str!("../README.md"),
    "# What is Preserves Schema?\n\n",
    include_str!("../doc/what-is-preserves-schema.md"),
    include_str!("../doc/example.md"),
)]

pub mod compiler;
/// Auto-generated Preserves Schema Metaschema types, parsers, and unparsers.
pub mod gen;
pub mod support;
pub mod syntax;

pub use support::Parse;
pub use support::Unparse;
pub use support::Deserialize;

pub use support::parse;
pub use support::parse_iovalue;
pub use support::unparse;
pub use support::unparse_iovalue;

pub const PRESERVES_SCHEMA_SPEC_VERSION: &'static str = "0.4.2";

#[cfg(test)]
mod tests {
    #[test]
    fn can_access_preserves_core() {
        use preserves::*;
        assert_eq!(format!("{:?}", IOValue::new(3 + 4)), "7");
    }

    #[test]
    fn simple_rendering() {
        use crate::syntax::block::*;
        use crate::*;

        let code = semiblock![
            seq!["f", parens!["a", "b", "c"]],
            seq!["f", parens!["a", "b", "c"]],
            seq!["f", parens!["a", "b", "c"]],
            seq!["f", parens!["a", "b", "c"]],
            seq!["f", parens!["a", "b", "c"]],
            seq!["f", parens!["a", "b", "c"]],
            seq!["g", parens![]],
            parens![]
        ];
        println!("{}", Formatter::to_string(&code));
    }

    #[test]
    fn metaschema_parsing() -> Result<(), std::io::Error> {
        use crate::gen::schema::*;
        use crate::support::Parse;
        use crate::support::Unparse;
        use preserves::{BinarySource, IOBinarySource, Reader};

        let mut f = std::fs::File::open("./schema.bin")?;
        let mut reader = IOBinarySource::new(&mut f).into_packed();
        let schema = reader.next_iovalue(true).expect("ok");
        let parsed = Schema::parse((&schema).into()).expect("successful parse");
        assert_eq!(schema, parsed.unparse().into());
        Ok(())
    }
}
