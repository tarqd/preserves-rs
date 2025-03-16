//! Interpreter for instances of Preserves Schema Metaschema, for schema-directed dynamic
//! parsing and unparsing of terms.

use crate::gen::schema::*;

use preserves2::Domain;
use preserves2::Map;
use preserves2::Value;
use preserves2::ValueImpl;
use preserves2::merge2;

/// Represents an environment mapping schema module names to [Schema] instances.
pub type Env<D> = Map<Vec<String>, Schema<D>>;

/// Context for a given interpretation of a [Schema].
#[derive(Debug)]
pub struct Context<'a, D: Domain> {
    pub env: &'a Env<D>,
    module: Vec<String>,
}

#[derive(Debug)]
enum DynField<D: Domain> {
    Simple(Value<D>),
    Compound(Map<Value<D>, Value<D>>),
}

impl<'a, D: Domain> Context<'a, D> {
    /// Construct a new [Context] with the given [Env].
    pub fn new(env: &'a Env<D>) -> Self {
        Context {
            env,
            module: Vec::new(),
        }
    }

    /// Parse `v` using the rule named `name` from the module at path `module` in `self.env`.
    /// Yields `Some(...)` if the parse succeeds, and `None` otherwise.
    pub fn dynamic_parse(&mut self, module: &Vec<String>, name: &str, v: &Value<D>) -> Option<Value<D>> {
        let old_module =
            (module.len() > 0).then(|| std::mem::replace(&mut self.module, module.clone()));
        let schema = self.env.get(&self.module);
        let definition = schema.and_then(|s| s.definitions.0.get(name));
        let result = definition.and_then(|d| d.dynamic_parse(self, v));
        if let Some(m) = old_module {
            self.module = m;
        }
        result
    }

    #[doc(hidden)]
    pub fn dynamic_unparse(&mut self, _module: &Vec<String>, _name: &str, _w: &Value<D>) -> Option<Value<D>> {
        panic!("Not yet implemented");
    }
}

impl<D: Domain> Definition<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<Value<D>> {
        match self {
            Definition::Or {
                pattern_0,
                pattern_1,
                pattern_n,
            } => pattern_0
                .dynamic_parse(ctxt, v)
                .or_else(|| pattern_1.dynamic_parse(ctxt, v))
                .or_else(|| pattern_n.iter().find_map(|p| p.dynamic_parse(ctxt, v))),
            Definition::And {
                pattern_0,
                pattern_1,
                pattern_n,
            } => pattern_0
                .dynamic_parse(ctxt, v)
                .and_then(|w0| {
                    pattern_1.dynamic_parse(ctxt, v).and_then(|w1| {
                        pattern_n.iter().fold(merge(w0, w1), |w, p| {
                            w.and_then(|w| p.dynamic_parse(ctxt, v).and_then(|wn| merge(w, wn)))
                        })
                    })
                })
                .map(|w| DynField::Compound(w).finish()),
            Definition::Pattern(p) => p.dynamic_parse(ctxt, v).map(|w| w.finish()),
        }
    }
}

impl<D: Domain> NamedAlternative<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<Value<D>> {
        self.pattern.dynamic_parse(ctxt, v).map(|w| {
            let mut fs = Vec::new();
            match w {
                DynField::Simple(field) => fs.push(field),
                DynField::Compound(fields) => {
                    if fields.len() > 0 {
                        fs.push(Value::new(fields))
                    }
                }
            }
            Value::record(Value::symbol(self.variant_label.clone()), fs)
        })
    }
}

impl<D: Domain> NamedPattern<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<Map<Value<D>, Value<D>>> {
        match self {
            NamedPattern::Named(b) => {
                let binding = &**b;
                binding
                    .pattern
                    .dynamic_parse(ctxt, v)
                    .map(|w| w.to_map(Some(&binding.name)))
            }
            NamedPattern::Anonymous(b) => b.dynamic_parse(ctxt, v).map(|w| w.to_map(None)),
        }
    }
}

impl<D: Domain> NamedSimplePattern<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<DynField<D>> {
        match self {
            NamedSimplePattern::Named(b) => {
                let binding = &**b;
                binding
                    .pattern
                    .dynamic_parse(ctxt, v)
                    .map(|w| DynField::Compound(w.to_map(Some(&binding.name))))
            }
            NamedSimplePattern::Anonymous(b) => b.dynamic_parse(ctxt, v),
        }
    }
}

impl<D: Domain> SimplePattern<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<DynField<D>> {
        match self {
            SimplePattern::Any => Some(DynField::Simple(v.clone())),
            SimplePattern::Atom { atom_kind } => match &**atom_kind {
                AtomKind::Boolean => v.as_boolean().map(|_| DynField::Simple(v.clone())),
                AtomKind::Double => v.as_double().map(|_| DynField::Simple(v.clone())),
                AtomKind::SignedInteger => v.as_signed_integer().map(|_| DynField::Simple(v.clone())),
                AtomKind::String => v.as_string().map(|_| DynField::Simple(v.clone())),
                AtomKind::ByteString => v.as_bytestring().map(|_| DynField::Simple(v.clone())),
                AtomKind::Symbol => v.as_symbol().map(|_| DynField::Simple(v.clone())),
            },
            SimplePattern::Embedded { .. } => v.as_embedded().map(|_| DynField::Simple(v.clone())),
            SimplePattern::Lit { value } => (v == value).then(|| DynField::Compound(Map::new())),
            SimplePattern::Seqof { pattern } => v
                .to_sequence().ok()
                .and_then(|vs| {
                    vs.map(|v| (**pattern).dynamic_parse(ctxt, &v).map(|w| w.finish()))
                        .collect::<Option<Vec<Value<D>>>>()
                })
                .map(|ws| DynField::Simple(Value::new(ws))),
            SimplePattern::Setof { pattern } => v
                .to_set().ok()
                .and_then(|vs| {
                    vs.map(|v| (**pattern).dynamic_parse(ctxt, &v).map(|w| w.finish()))
                        .collect::<Option<Vec<Value<D>>>>()
                })
                .map(|ws| DynField::Simple(Value::new(ws))),
            SimplePattern::Dictof { key, value } => v
                .to_dictionary().ok()
                .and_then(|d| {
                    d.map(|(k, v)| {
                        (**key).dynamic_parse(ctxt, &k).and_then(|kw| {
                            (**value)
                                .dynamic_parse(ctxt, &v)
                                .map(|vw| (kw.finish(), vw.finish()))
                        })
                    }).collect::<Option<Map<Value<D>, Value<D>>>>()
                })
                .map(|d| DynField::Simple(Value::new(d))),
            SimplePattern::Ref(r) => ctxt
                .dynamic_parse(&r.module.0, &r.name, v)
                .map(DynField::Simple),
        }
    }
}

impl<D: Domain> CompoundPattern<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<Map<Value<D>, Value<D>>> {
        match self {
            CompoundPattern::Rec { label, fields } => v.is_record().then(|| {
                (**label).dynamic_parse(ctxt, &v.label()).and_then(|lw| {
                    (**fields)
                        .dynamic_parse(ctxt, &Value::new(v.iter().collect::<Vec<_>>()))
                        .and_then(|fsw| merge(lw, fsw))
                })
            })?,
            CompoundPattern::Tuple { patterns } => v.to_sequence().ok().and_then(|vs| {
                let vs = vs.collect::<Vec<_>>();
                if vs.len() >= patterns.len() {
                    patterns
                        .iter()
                        .zip(vs)
                        .fold(Some(Map::new()), |acc, (p, v)| {
                            acc.and_then(|acc| p.dynamic_parse(ctxt, &v).and_then(|w| merge(acc, w)))
                        })
                } else {
                    None
                }
            }),
            CompoundPattern::TuplePrefix { fixed, variable } => {
                v.to_sequence().ok().and_then(|vs| {
                    let vs = vs.collect::<Vec<_>>();
                    if vs.len() >= fixed.len() {
                        fixed
                            .iter()
                            .zip(vs.iter())
                            .fold(Some(Map::new()), |acc, (p, v)| {
                                acc.and_then(|acc| {
                                    p.dynamic_parse(ctxt, &v).and_then(|w| merge(acc, w))
                                })
                            })
                            .and_then(|fixed_ws| {
                                let remainder = Value::new(vs[fixed.len()..].to_vec());
                                (**variable).dynamic_parse(ctxt, &remainder).and_then(
                                    |variable_ws| merge(fixed_ws, variable_ws.unwrap_compound()),
                                )
                            })
                    } else {
                        None
                    }
                })
            }
            CompoundPattern::Dict { entries } => v.to_dictionary().ok().and_then(|d| {
                let d = d.collect::<Map<_,_>>();
                (**entries).0.iter().fold(Some(Map::new()), |acc, (k, p)| {
                    acc.and_then(|acc| {
                        d.get(k).and_then(|v| {
                            p.dynamic_parse(ctxt, v)
                                .and_then(|w| merge(acc, w.unwrap_compound()))
                        })
                    })
                })
            }),
        }
    }
}

impl<D: Domain> Pattern<D> {
    fn dynamic_parse(&self, ctxt: &mut Context<D>, v: &Value<D>) -> Option<DynField<D>> {
        match self {
            Pattern::SimplePattern(b) => (**b).dynamic_parse(ctxt, v),
            Pattern::CompoundPattern(b) => (**b).dynamic_parse(ctxt, v).map(DynField::Compound),
        }
    }
}

impl<D: Domain> DynField<D> {
    fn finish(self) -> Value<D> {
        match self {
            DynField::Simple(v) => v,
            DynField::Compound(v) => Value::new(v),
        }
    }

    fn to_map(self, key: Option<&str>) -> Map<Value<D>, Value<D>> {
        match self {
            DynField::Simple(v) => {
                let mut d = Map::new();
                if let Some(k) = key {
                    d.insert(Value::symbol(k.to_string()), v);
                }
                d
            }
            DynField::Compound(d) => d,
        }
    }

    fn unwrap_compound(self) -> Map<Value<D>, Value<D>> {
        match self {
            DynField::Simple(_) => panic!("Cannot unwrap DynField::Simple to compound fields"),
            DynField::Compound(d) => d,
        }
    }
}

fn merge<D: Domain>(a: Map<Value<D>, Value<D>>, b: Map<Value<D>, Value<D>>) -> Option<Map<Value<D>, Value<D>>> {
    merge2(Value::new(a), Value::new(b)).map(
        |d| d.to_dictionary().expect("merge to yield Dictionary").collect())
}
