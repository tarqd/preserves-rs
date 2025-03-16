#![doc = concat!(
    include_str!("../README.md"),
    "# What is Preserves Schema?\n\n",
    include_str!("../doc/what-is-preserves-schema.md"),
    include_str!("../doc/example.md"),
)]

pub mod compiler;
/// Auto-generated Preserves Schema Metaschema types, parsers, and unparsers.
pub mod gen;
//pub mod support;
pub mod support2;
pub mod syntax;

pub use support2::Codec;
pub use support2::Deserialize;

#[cfg(test)]
mod tests {
    #[test]
    fn can_access_preserves_core() {
        use preserves2::*;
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
        use crate::support2::Parse;
        use crate::support2::Unparse;
        use preserves2::{BinarySource, IOBinarySource, IOValues};

        let mut f = std::fs::File::open("./schema.bin")?;
        let mut i = IOValues::new(IOBinarySource::new(&mut f).into_packed());
        let schema = i.next().expect("eof").expect("ok");
        let language = crate::gen::Language::default();
        let parsed = Schema::parse(&language, (&schema).into()).expect("successful parse");
        assert_eq!(schema, parsed.unparse(&language).into());
        Ok(())
    }
}

#[macro_export]
macro_rules! define_language {
    ($fname:ident () : $lang:ident < $default_domain:ty > { $($field:ident : $($type:ident)::+ ,)* }) => {
        pub struct $lang<D: $crate::support2::preserves2::Domain> {
            $(pub $field: std::sync::Arc<$($type)::*<D>>),*
        }

        $(impl<'a, D: $crate::support2::preserves2::Domain> From<&'a $lang<D>> for &'a $($type)::*<D> {
            fn from(v: &'a $lang<D>) -> Self {
                &v.$field
            }
        })*

        impl<D: $crate::support2::preserves2::Domain> $crate::support2::ValueCodec
            for $lang<D> {}

        mod $fname {
            use super::*;
            lazy_static::lazy_static! {
                pub static ref GLOBAL_LANG: std::sync::Arc<$lang<$default_domain>> =
                    std::sync::Arc::new($lang {
                        $($field: std::sync::Arc::new($($type)::*::default())),*
                    });
            }
        }

        impl $lang<$default_domain> {
            pub fn arc() -> &'static std::sync::Arc<$lang<$default_domain>> {
                &*$fname::GLOBAL_LANG
            }
        }

        pub fn $fname() -> &'static $lang<$default_domain> {
            &*$fname::GLOBAL_LANG
        }
    };
}
