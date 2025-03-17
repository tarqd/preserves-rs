// Selectors operate on IOValues because the AST includes keys of IOValue type.
// If we could make Schemas produce generics...

use crate::context::Context;
use crate::predicate::CompiledPredicate;
use crate::predicate::Predicate;
use crate::schemas::path;
use crate::CompilationError;

use num::bigint::BigInt;
use num::traits::cast::FromPrimitive;
use num::traits::cast::ToPrimitive;

use preserves2::AtomClass;
use preserves2::CompoundClass;
use preserves2::IOValue;
use preserves2::SignedInteger;
use preserves2::ValueClass;
use preserves2::ValueImpl;

use preserves_schema::support2::interpret;

use std::cell::RefCell;
use std::iter::Iterator;
use std::rc::Rc;

pub trait StepMaker {
    fn connect(&self, step: Node) -> Result<Node, CompilationError>;
}

pub trait Step: std::fmt::Debug {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue);
    fn finish(&mut self);
    fn reset(&mut self) -> Vec<IOValue>;
}

macro_rules! delegate_finish_and_reset {
    ($self:ident, $target:expr) => {
        fn finish(&mut $self) { $target.finish() }
        fn reset(&mut $self) -> Vec<IOValue> { $target.reset() }
    }
}

#[derive(Clone, Debug)]
pub struct Node(pub Rc<RefCell<dyn Step>>);

#[derive(Debug)]
struct AxisStep {
    step: Node,
    axis: path::Axis,
}

#[derive(Debug)]
struct CompareStep {
    op: path::Comparison,
    literal: IOValue,
    step: Node,
}

#[derive(Debug)]
struct RegexStep {
    regex: regex::Regex,
    step: Node,
}

#[derive(Debug)]
struct TestStep {
    pred: CompiledPredicate,
    step: Node,
}

#[derive(Debug)]
struct RealStep {
    step: Node,
}

#[derive(Debug)]
struct IntStep {
    step: Node,
}

#[derive(Debug)]
struct VecCollector {
    accumulator: Vec<IOValue>,
}

#[derive(Debug)]
pub struct BoolCollector {
    seen_value: bool,
}

#[derive(Debug)]
struct KindStep {
    kind: ValueClass,
    step: Node,
}

#[derive(Debug)]
pub struct CountCollector {
    count: usize,
}

#[derive(Debug)]
struct CountStep {
    step: Node,
    counter: Node,
}

impl Node {
    fn new<S: Step + 'static>(s: S) -> Self {
        Node(Rc::new(RefCell::new(s)))
    }

    pub fn test(&self, ctxt: &mut Context, value: &IOValue) -> bool {
        !self.exec(ctxt, value).is_empty()
    }

    pub fn accept(&self, ctxt: &mut Context, value: &IOValue) {
        self.0.borrow_mut().accept(ctxt, value)
    }

    pub fn finish(&self) {
        self.0.borrow_mut().finish()
    }

    pub fn reset(&self) -> Vec<IOValue> {
        self.0.borrow_mut().reset()
    }

    pub fn exec(&self, ctxt: &mut Context, value: &IOValue) -> Vec<IOValue> {
        self.accept(ctxt, value);
        self.finish();
        self.reset()
    }
}

impl StepMaker for path::Selector {
    fn connect(&self, step: Node) -> Result<Node, CompilationError> {
        self.0.connect(step)
    }
}

impl<S: StepMaker> StepMaker for Vec<S> {
    fn connect(&self, mut step: Node) -> Result<Node, CompilationError> {
        for s in self.iter().rev() {
            step = s.connect(step)?;
        }
        Ok(step)
    }
}

impl StepMaker for path::Step {
    fn connect(&self, step: Node) -> Result<Node, CompilationError> {
        match self {
            path::Step::Axis(b) => (&**b).connect(step),
            path::Step::Filter(b) => (&**b).connect(step),
            path::Step::Function(b) => (&**b).connect(step),
        }
    }
}

impl StepMaker for path::Axis {
    fn connect(&self, step: Node) -> Result<Node, CompilationError> {
        Ok(Node::new(AxisStep {
            step,
            axis: self.clone(),
        }))
    }
}

fn descendants(ctxt: &mut Context, step: &mut Node, v: &IOValue) {
    step.accept(ctxt, v);
    for c in v.children() {
        ctxt.with_path_step(c.as_ref(), |ctxt| descendants(ctxt, step, c.as_ref()));
    }
}

impl Step for AxisStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        ctxt.with_path_step(value, |ctxt| match &self.axis {
            path::Axis::Values => {
                for c in value.value().children() {
                    self.step.accept(ctxt, c.as_ref())
                }
            }
            path::Axis::Descendants => descendants(ctxt, &mut self.step, value),
            path::Axis::At { key } => match value.value_class() {
                ValueClass::Atomic(AtomClass::String) =>
                    step_index(ctxt,
                               value.as_string().unwrap().chars(),
                               key.into(),
                               |c| IOValue::new(String::from(c)),
                               &mut self.step),
                ValueClass::Atomic(AtomClass::Symbol) =>
                    step_index(ctxt,
                               value.as_symbol().unwrap().chars(),
                               key.into(),
                               |c| IOValue::new(String::from(c)),
                               &mut self.step),
                ValueClass::Compound(CompoundClass::Record) |
                ValueClass::Compound(CompoundClass::Sequence) =>
                    step_index(ctxt, value.iter(), key.into(), |v| v.into(), &mut self.step),
                ValueClass::Compound(CompoundClass::Dictionary) => {
                    if let Some(v) = value.get(&key) {
                        self.step.accept(ctxt, &v.into())
                    }
                }
                _ => (),
            },
            path::Axis::Label => {
                if value.is_record() {
                    self.step.accept(ctxt, value.label().as_ref())
                }
            }
            path::Axis::Keys => match value.value_class() {
                ValueClass::Atomic(AtomClass::String) =>
                    step_keys(ctxt, value.as_string().unwrap().len(), &mut self.step),
                ValueClass::Atomic(AtomClass::Symbol) =>
                    step_keys(ctxt, value.as_symbol().unwrap().len(), &mut self.step),
                ValueClass::Atomic(AtomClass::ByteString) =>
                    step_keys(ctxt, value.as_bytestring().unwrap().len(), &mut self.step),
                ValueClass::Compound(CompoundClass::Record) |
                ValueClass::Compound(CompoundClass::Sequence) =>
                    step_keys(ctxt, value.len(), &mut self.step),
                ValueClass::Compound(CompoundClass::Dictionary) => {
                    for k in value.keys() {
                        self.step.accept(ctxt, k.as_ref())
                    }
                }
                _ => (),
            },
            path::Axis::Length => match value.value_class() {
                ValueClass::Atomic(AtomClass::String) =>
                    self.step.accept(ctxt, &IOValue::new(value.as_string().unwrap().len())),
                ValueClass::Atomic(AtomClass::Symbol) =>
                    self.step.accept(ctxt, &IOValue::new(value.as_symbol().unwrap().len())),
                ValueClass::Atomic(AtomClass::ByteString) =>
                    self.step.accept(ctxt, &IOValue::new(value.as_bytestring().unwrap().len())),
                ValueClass::Compound(CompoundClass::Record) |
                ValueClass::Compound(CompoundClass::Sequence) |
                ValueClass::Compound(CompoundClass::Dictionary) =>
                    self.step.accept(ctxt, &IOValue::new(value.len())),
                _ => self.step.accept(ctxt, &IOValue::new(0)),
            },
            path::Axis::Annotations => {
                if let Some(cs) = value.annotations() {
                    for c in cs.iter() {
                        self.step.accept(ctxt, c)
                    }
                }
            }
            path::Axis::Embedded => {
                if let Some(d) = value.as_embedded() {
                    self.step.accept(ctxt, &d)
                }
            }
            path::Axis::Parse { module, name } => {
                if let Some(p) =
                    interpret::Context::new(&ctxt.env.0).dynamic_parse(module, name, value.into())
                {
                    self.step.accept(ctxt, p.as_ref())
                }
            }
            path::Axis::Unparse { module, name } => {
                if let Some(p) =
                    interpret::Context::new(&ctxt.env.0).dynamic_unparse(module, name, value.into())
                {
                    self.step.accept(ctxt, p.as_ref())
                }
            }
        })
    }

    delegate_finish_and_reset!(self, self.step);
}

fn step_index<T, Ts: Iterator<Item = T>, F: FnOnce(T) -> IOValue>(
    ctxt: &mut Context,
    mut vs: Ts,
    key: &IOValue,
    f: F,
    step: &mut Node,
) {
    if let Some(Ok(i)) = key.value().as_usize() {
        match vs.nth(i) {
            None => (),
            Some(v) => step.accept(ctxt, &f(v)),
        }
    }
}

fn step_keys(ctxt: &mut Context, count: usize, step: &mut Node) {
    for i in 0..count {
        step.accept(ctxt, &IOValue::new(i))
    }
}

impl StepMaker for path::Filter {
    fn connect(&self, step: Node) -> Result<Node, CompilationError> {
        match self {
            path::Filter::Nop => Ok(step),
            path::Filter::Compare { op, literal } => Ok(Node::new(CompareStep {
                op: (**op).clone(),
                literal: literal.clone().into(),
                step,
            })),
            path::Filter::Regex { regex } => Ok(Node::new(RegexStep {
                regex: regex::Regex::new(regex)?,
                step,
            })),
            path::Filter::Test { pred } => Ok(Node::new(TestStep {
                pred: (&**pred).compile()?,
                step,
            })),
            path::Filter::Real => Ok(Node::new(RealStep { step })),
            path::Filter::Int => Ok(Node::new(IntStep { step })),
            path::Filter::Kind { kind } => Ok(Node::new(KindStep {
                kind: match &**kind {
                    path::ValueKind::Boolean => ValueClass::Atomic(AtomClass::Boolean),
                    path::ValueKind::Double => ValueClass::Atomic(AtomClass::Double),
                    path::ValueKind::SignedInteger => ValueClass::Atomic(AtomClass::SignedInteger),
                    path::ValueKind::String => ValueClass::Atomic(AtomClass::String),
                    path::ValueKind::ByteString => ValueClass::Atomic(AtomClass::ByteString),
                    path::ValueKind::Symbol => ValueClass::Atomic(AtomClass::Symbol),
                    path::ValueKind::Record => ValueClass::Compound(CompoundClass::Record),
                    path::ValueKind::Sequence => ValueClass::Compound(CompoundClass::Sequence),
                    path::ValueKind::Set => ValueClass::Compound(CompoundClass::Set),
                    path::ValueKind::Dictionary => ValueClass::Compound(CompoundClass::Dictionary),
                    path::ValueKind::Embedded => ValueClass::Embedded,
                },
                step,
            })),
        }
    }
}

impl Step for CompareStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        if match self.op {
            path::Comparison::Eq => value == &self.literal,
            path::Comparison::Ne => value != &self.literal,
            path::Comparison::Lt => value < &self.literal,
            path::Comparison::Ge => value >= &self.literal,
            path::Comparison::Gt => value > &self.literal,
            path::Comparison::Le => value <= &self.literal,
        } {
            self.step.accept(ctxt, value)
        }
    }

    delegate_finish_and_reset!(self, self.step);
}

impl Step for RegexStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        if let Some(s) = value.as_string().or_else(|| value.as_symbol()) {
            if self.regex.is_match(&s) {
                self.step.accept(ctxt, value)
            }
        }
    }

    delegate_finish_and_reset!(self, self.step);
}

impl Step for TestStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        if self.pred.test(ctxt, value) {
            self.step.accept(ctxt, value)
        }
    }

    delegate_finish_and_reset!(self, self.step);
}

impl Step for RealStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        if let Some(i) = value.as_signed_integer() {
            if let Some(r) = BigInt::from(i.as_ref()).to_f64() {
                self.step.accept(ctxt, &IOValue::new(r))
            }
        } else if let Some(_) = value.as_double() {
            self.step.accept(ctxt, value)
        }
    }

    delegate_finish_and_reset!(self, self.step);
}

impl Step for IntStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        if let Some(_) = value.as_signed_integer() {
            self.step.accept(ctxt, value)
        } else if let Some(d) = value.as_double() {
            if let Some(i) = BigInt::from_f64(f64::from(d)) {
                self.step.accept(ctxt, &IOValue::new(SignedInteger::from(i)))
            }
        }
    }

    delegate_finish_and_reset!(self, self.step);
}

impl VecCollector {
    fn new() -> Node {
        Node::new(VecCollector {
            accumulator: Vec::new(),
        })
    }
}

impl Step for VecCollector {
    fn accept(&mut self, _ctxt: &mut Context, value: &IOValue) {
        self.accumulator.push(value.clone())
    }

    fn finish(&mut self) {}

    fn reset(&mut self) -> Vec<IOValue> {
        std::mem::take(&mut self.accumulator)
    }
}

impl BoolCollector {
    pub fn new() -> Node {
        Node::new(BoolCollector { seen_value: false })
    }
}

impl Step for BoolCollector {
    fn accept(&mut self, _ctxt: &mut Context, _value: &IOValue) {
        self.seen_value = true
    }

    fn finish(&mut self) {}

    fn reset(&mut self) -> Vec<IOValue> {
        let result = if self.seen_value {
            vec![IOValue::new(true)]
        } else {
            vec![]
        };
        self.seen_value = false;
        result
    }
}

impl Step for KindStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        if value.value_class() == self.kind {
            self.step.accept(ctxt, value)
        }
    }

    delegate_finish_and_reset!(self, self.step);
}

impl path::Selector {
    pub fn compile(&self) -> Result<Node, CompilationError> {
        self.connect(VecCollector::new())
    }

    pub fn exec(
        &self,
        ctxt: &mut Context,
        value: &IOValue,
    ) -> Result<Vec<IOValue>, CompilationError> {
        Ok(self.compile()?.exec(ctxt, value))
    }
}

impl StepMaker for path::Function {
    fn connect(&self, step: Node) -> Result<Node, CompilationError> {
        // For now, there's just one function: `count`.
        Ok(Node::new(CountStep {
            step,
            counter: self.selector.connect(CountCollector::new())?,
        }))
    }
}

impl CountCollector {
    pub fn new() -> Node {
        Node::new(CountCollector { count: 0 })
    }
}

impl Step for CountCollector {
    fn accept(&mut self, _ctxt: &mut Context, _value: &IOValue) {
        self.count += 1
    }

    fn finish(&mut self) {}

    fn reset(&mut self) -> Vec<IOValue> {
        let result = vec![IOValue::new(self.count)];
        self.count = 0;
        result
    }
}

impl Step for CountStep {
    fn accept(&mut self, ctxt: &mut Context, value: &IOValue) {
        let count = &self.counter.exec(ctxt, value)[0];
        self.step.accept(ctxt, count)
    }

    delegate_finish_and_reset!(self, self.step);
}
