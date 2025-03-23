use crate::gen::schema::*;
use crate::syntax::block::constructors::*;
use crate::syntax::block::Item;
use crate::*;

use super::context::FunctionContext;
use super::context::ModuleContext;
use super::context::ModuleContextMode;
use super::context::RefRenderStyle;
use super::names;
use super::types::*;

#[derive(Debug)]
pub struct ParserPlugin;

impl compiler::Plugin for ParserPlugin {
    fn generate_definition(
        &self,
        module_ctxt: &mut ModuleContext,
        definition_name: &str,
        definition: &Definition,
    ) {
        if let ModuleContextMode::TargetGeneric = module_ctxt.mode {
            gen_definition_parser(module_ctxt, definition_name, definition)
        }
    }
}

pub fn gen_definition_parser(m: &mut ModuleContext, n: &str, d: &Definition) {
    let ty = definition_type(&m.module_path, Purpose::Codegen, n, d);

    m.define_function(n, ty.self_ref.clone(), |mut ctxt| {
        let mut body = vec![];

        match d {
            Definition::Or {
                pattern_0,
                pattern_1,
                pattern_n,
            } => {
                let mut ps = vec![&**pattern_0, &**pattern_1];
                ps.extend(pattern_n);
                for NamedAlternative {
                    variant_label: name,
                    pattern: pat,
                } in ps
                {
                    let fname = seq![
                        "parse_",
                        names::render_fieldname_unescaped(n),
                        "_",
                        names::render_fieldname_unescaped(name)
                    ];
                    let ctorname = item(name![
                        names::render_constructor(n),
                        names::render_constructor(name)
                    ]);
                    ctxt.m
                        .define_function(&(n.to_owned() + "::" + name), ty.self_ref.clone(), |mut ctxt| {
                            let mut body = Vec::new();
                            let dest = pattern_parser(&mut ctxt, pat, ValueSource::value("value"), &mut body);
                            let dest = dest.as_ref().map(String::as_str);
                            construct(&ctxt, ctorname, &pattern_type(pat), dest, &mut body);

                            item(seq![
                                "fn ",
                                fname.clone(),
                                ctxt.m.parse_unparse_generic_decls(&ty),
                                "(_ctxt: _L, value: &",
                                ctxt.m.any_type(),
                                ") -> ",
                                "_support::ReaderResult<",
                                names::render_constructor(n),
                                ty.generic_arg(ctxt.m),
                                "> ",
                                codeblock(body)
                            ])
                        });
                    body.push(item(seq![
                        "if let Ok(r) = ",
                        fname,
                        "(_ctxt, value) { return Ok(r); }"
                    ]));
                }
                body.push(item(seq![ctxt.err_code()]));
            }
            Definition::And {
                pattern_0,
                pattern_1,
                pattern_n,
            } => {
                let mut ps = vec![&**pattern_0, &**pattern_1];
                ps.extend(pattern_n);
                for e in &ps {
                    named_pattern_parser(&mut ctxt, e, ValueSource::value("value"), &mut body);
                }
                construct(
                    &ctxt,
                    item(names::render_constructor(n)),
                    &record_type(&ps),
                    None,
                    &mut body,
                );
            }
            Definition::Pattern(p) => {
                let dest = pattern_parser(&mut ctxt, p, ValueSource::value("value"), &mut body);
                let dest = dest.as_ref().map(String::as_str);
                construct(
                    &ctxt,
                    item(names::render_constructor(n)),
                    &pattern_type(p),
                    dest,
                    &mut body,
                );
            }
        }

        item(seq![
            "impl",
            ctxt.m.parse_unparse_generic_decls(&ty),
            " _support::Parse",
            anglebrackets!["_L", ctxt.m.dom_type()],
            " for ",
            names::render_constructor(n),
            ty.generic_arg(ctxt.m),
            " ",
            codeblock![seq![
                "fn parse(_ctxt: _L, value: &",
                ctxt.m.any_type(),
                ")",
                " -> _support::ReaderResult<Self> ",
                codeblock(body)
            ]]
        ])
    });
}

fn construct(
    ctxt: &FunctionContext,
    ctorname: Item,
    ty: &TSimple,
    dest: Option<&str>,
    body: &mut Vec<Item>,
) {
    match ty {
        TSimple::Field(TField::Unit) => body.push(item(seq!["Ok(", ctorname, ")"])),
        TSimple::Field(fieldty) => body.push(item(seq![
            "Ok(",
            ctorname,
            parens![store_wrap(ctxt, true, fieldty, dest.unwrap())],
            ")"
        ])),
        TSimple::Record(_) => body.push(item(seq![
            "Ok(",
            ctorname,
            " ",
            braces(
                ctxt.captures
                    .iter()
                    .map(|c| item(seq![
                        c.field_name.clone(),
                        ": ",
                        store_wrap(ctxt, true, &c.ty, &c.source_expr)
                    ]))
                    .collect()
            ),
            ")"
        ])),
    }
}

fn store_wrap(ctxt: &FunctionContext, direct: bool, ty: &TField, expr: &str) -> String {
    match ty {
        TField::Unit | TField::Array(_) | TField::Set(_) | TField::Map(_, _) => expr.to_owned(),
        TField::Ref(r) => {
            if !direct || !r.directly_reaches(ctxt.m, &ctxt.defining) {
                expr.to_owned()
            } else {
                format!("std::boxed::Box::new({})", expr)
            }
        }
        TField::Base(_) | TField::Embedded => format!("{}", expr),
        TField::Any => format!("{}.clone()", expr),
    }
}

enum ValueSource<'a> {
    Value(&'a str),
    Iterator(&'a str),
}

/// Invariant: the str associated with a ValueSource::Value denotes a value of type &Value<_D>.
impl<'a> ValueSource<'a> {
    fn value(s: &'a str) -> Self {
        ValueSource::Value(s)
    }

    fn iterator(s: &'a str) -> Self {
        ValueSource::Iterator(s)
    }

    fn unwrap_value(&self, ctxt: &mut FunctionContext, body: &mut Vec<Item>) -> String {
        match self {
            ValueSource::Value(s) => s.to_string(),
            ValueSource::Iterator(s) => {
                let collected = ctxt.gentempname();
                ctxt.define_atom(body, &collected, item(
                    seq!["preserves::Value::new(", s.to_string(), ".collect::<Vec<_>>())"]));
                collected
            }
        }
    }

    fn unwrap_iterator(&self, ctxt: &mut FunctionContext, body: &mut Vec<Item>) -> String {
        match self {
            ValueSource::Value(s) => {
                let iterator = ctxt.gentempname();
                ctxt.declare_compound(body, &iterator, item(
                    seq!["_support::_expect(", s.to_string(), ".to_sequence())?"]));
                iterator
            }
            ValueSource::Iterator(s) => s.to_string(),
        }
    }
}

fn simple_pattern_parser(
    ctxt: &mut FunctionContext,
    p: &SimplePattern,
    src: ValueSource<'_>,
    body: &mut Vec<Item>,
) -> String {
    let dest = ctxt.gentempname();
    match p {
        SimplePattern::Any => {
            let src_val = src.unwrap_value(ctxt, body);
            ctxt.define_atom(body, &dest, item(src_val));
            dest
        }
        SimplePattern::Atom { atom_kind: k } => {
            let converter = match k {
                AtomKind::Boolean => "to_boolean())?",
                AtomKind::Double => "to_double())?.into()",
                AtomKind::SignedInteger => "to_signed_integer())?.into_owned()",
                AtomKind::String => "to_str())?.into_owned()",
                AtomKind::ByteString => "to_bytestring())?.into_owned()",
                AtomKind::Symbol => "to_symbol())?.into_owned()",
            };
            let src_val = src.unwrap_value(ctxt, body);
            ctxt.define_atom(body, &dest, item(seq!["_support::_expect(", src_val, ".", converter]));
            dest
        }
        SimplePattern::Embedded { .. } => {
            let src_val = src.unwrap_value(ctxt, body);
            ctxt.define_atom(body, &dest, item(seq![parens![seq![
                "_support::_expect(", src_val, ".to_embedded())?.into_owned()"]]]));
            dest
        }
        SimplePattern::Lit { value } => {
            let src_val = src.unwrap_value(ctxt, body);
            body.push(item(seq![
                "if ",
                src_val,
                " != ",
                ctxt.m.define_literal(value.into()),
                " { return ",
                ctxt.err_code(),
                "; }"
            ]));
            ctxt.define_atom(body, &dest, item("()"));
            dest
        }
        SimplePattern::Seqof { pattern } => {
            let src_iter = src.unwrap_iterator(ctxt, body);
            let tmp = ctxt.gentempname();
            let mut inner = Vec::new();
            let item_dest = simple_pattern_parser(ctxt, pattern, ValueSource::value(&tmp), &mut inner);
            inner.push(item(seq![
                dest.to_owned(),
                ".push(",
                store_wrap(ctxt, false, &field_type(pattern), &item_dest),
                ");"
            ]));
            ctxt.declare_compound(body, &dest, item(seq![
                "std::vec::Vec::new()"]));
            body.push(item(seq![
                "for ",
                tmp,
                " in ",
                src_iter,
                " ",
                codeblock(inner)
            ]));
            dest
        }
        SimplePattern::Setof { pattern } => {
            let tmp = ctxt.gentempname();
            let mut inner = Vec::new();
            let item_dest = simple_pattern_parser(ctxt, pattern, ValueSource::value(&tmp), &mut inner);
            inner.push(item(seq![
                dest.to_owned(),
                ".insert(",
                store_wrap(ctxt, false, &field_type(pattern), &item_dest),
                ");"
            ]));
            ctxt.declare_compound(body, &dest, item("preserves::Set::new()"));
            let src_val = src.unwrap_value(ctxt, body);
            body.push(item(seq![
                "for ", tmp, " in _support::_expect(", src_val, ".to_set())?", " ",
                codeblock(inner)
            ]));
            dest
        }
        SimplePattern::Dictof { key, value } => {
            let tmp_key = ctxt.gentempname();
            let tmp_value = ctxt.gentempname();
            let mut inner = Vec::new();
            let key_dest = simple_pattern_parser(ctxt, key, ValueSource::value(&tmp_key), &mut inner);
            let value_dest = simple_pattern_parser(ctxt, value, ValueSource::value(&tmp_value), &mut inner);
            inner.push(item(seq![
                dest.to_owned(),
                ".insert(",
                store_wrap(ctxt, false, &field_type(key), &key_dest),
                ", ",
                store_wrap(ctxt, false, &field_type(value), &value_dest),
                ");"
            ]));
            ctxt.declare_compound(body, &dest, item("preserves::Map::new()"));
            let src_val = src.unwrap_value(ctxt, body);
            body.push(item(seq!["if !", src_val.clone(), ".is_dictionary() ", braces![
                seq![ctxt.err_code(), "?"]
            ]]));
            body.push(item(seq![
                "for (",
                tmp_key,
                ", ",
                tmp_value,
                ")",
                " in ",
                src_val,
                ".entries()",
                " ",
                codeblock(inner)
            ]));
            dest
        }
        SimplePattern::Ref(r) => {
            let tf = name![ctxt.m.render_ref(r, RefRenderStyle::Bare), "parse"];
            // If we have a ValueSource::Iterator, ideally we'd have a separate entry point
            // to references to allow them to consume directly from it. However that's a lot
            // of work. For now, collect it into a value and hand that off instead.
            let src_val = src.unwrap_value(ctxt, body);
            ctxt.define_atom(body, &dest, item(seq![tf, parens!["_ctxt", seq!["&", src_val]], "?"]));
            dest
        }
    }
}

fn fixed_sequence_parser(
    ctxt: &mut FunctionContext,
    ps: &[NamedPattern],
    src: ValueSource<'_>,
    body: &mut Vec<Item>,
) {
    for p in ps {
        let tmp = ctxt.gentempname();
        let src_iter = src.unwrap_iterator(ctxt, body);
        ctxt.define_atom(
            body,
            &tmp,
            item(seq!["&", src_iter, ".next().ok_or_else(|| ", ctxt.syntax_err_code(), ")?"]),
        );
        named_pattern_parser(ctxt, p, ValueSource::value(&tmp), body);
    }
}

fn named_pattern_parser(
    ctxt: &mut FunctionContext,
    p: &NamedPattern,
    src: ValueSource<'_>,
    body: &mut Vec<Item>,
) {
    match p {
        NamedPattern::Anonymous(p) => {
            pattern_parser(ctxt, p, src, body);
        }
        NamedPattern::Named(b) => {
            let Binding { name, pattern } = &**b;
            let dest = simple_pattern_parser(ctxt, pattern, src, body);
            let capture_ty = field_type(pattern);
            ctxt.capture(names::render_fieldname(name), capture_ty, dest);
        }
    }
}

fn pattern_parser(
    ctxt: &mut FunctionContext,
    p: &Pattern,
    src: ValueSource<'_>,
    body: &mut Vec<Item>,
) -> Option<String> {
    match p {
        Pattern::SimplePattern(s) => Some(simple_pattern_parser(ctxt, s, src, body)),
        Pattern::CompoundPattern(c) => {
            match &**c {
                CompoundPattern::Rec { label, fields } => {
                    let ltmp = ctxt.gentempname();
                    let ftmp = ctxt.gentempname();
                    let src_val = src.unwrap_value(ctxt, body);
                    body.push(item(seq!["if !", src_val.clone(), ".is_record() ", braces![
                        seq![ctxt.err_code(), "?"]
                    ]]));
                    ctxt.define_atom(body, &ltmp, item(seq!["&", src_val.clone(), ".label()"]));
                    ctxt.declare_compound(body, &ftmp, item(seq![src_val, ".iter()"]));
                    named_pattern_parser(
                        ctxt,
                        &**label,
                        ValueSource::value(&ltmp),
                        body);
                    named_pattern_parser(
                        ctxt,
                        &**fields,
                        ValueSource::iterator(&ftmp),
                        body,
                    );
                }
                CompoundPattern::Tuple { patterns } => {
                    let src = src.unwrap_iterator(ctxt, body);
                    fixed_sequence_parser(ctxt, patterns, ValueSource::iterator(&src), body);
                }
                CompoundPattern::TuplePrefix { fixed, variable } => {
                    let src = src.unwrap_iterator(ctxt, body);
                    fixed_sequence_parser(ctxt, fixed, ValueSource::iterator(&src), body);
                    named_pattern_parser(
                        ctxt,
                        &promote(variable),
                        ValueSource::iterator(&src),
                        body,
                    );
                }
                CompoundPattern::Dict { entries } => {
                    let dtmp = ctxt.gentempname();
                    let src_val = src.unwrap_value(ctxt, body);
                    ctxt.define_atom(body, &dtmp, item(src_val));
                    for (key_lit, value_pat) in entries.0.iter() {
                        let vtmp = ctxt.gentempname();
                        let init_expr = item(seq![
                            "&",
                            dtmp.to_owned(),
                            ".get",
                            parens![ctxt.m.define_literal(key_lit.into())],
                            ".ok_or_else(|| ",
                            ctxt.syntax_err_code(),
                            ")?"
                        ]);
                        ctxt.define_atom(body, &vtmp, init_expr);
                        named_pattern_parser(ctxt, &promote(value_pat), ValueSource::value(&vtmp), body);
                    }
                }
            }
            None
        }
    }
}
