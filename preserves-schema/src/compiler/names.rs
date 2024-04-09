use convert_case::{Case, Casing};
use super::rskw::escape_kw;

pub fn render_constructor(n: &str) -> String {
    escape_kw(render_constructor_unescaped(n))
}

pub fn render_fieldname(n: &str) -> String {
    escape_kw(render_fieldname_unescaped(n))
}

pub fn render_modname(n: &str) -> String {
    escape_kw(render_modname_unescaped(n))
}

pub fn render_constructor_unescaped(n: &str) -> String {
    n.to_case(Case::UpperCamel)
}

pub fn render_fieldname_unescaped(n: &str) -> String {
    n.to_case(Case::Snake)
}

pub fn render_modname_unescaped(n: &str) -> String {
    n.to_case(Case::Snake)
}
