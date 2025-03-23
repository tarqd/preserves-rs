#![allow(unused_parens)]
#![allow(unused_imports)]
#![cfg_attr(rustfmt, rustfmt_skip)]

use std::convert::TryFrom;
use crate::support as _support;
use _support::Deserialize;
use _support::Parse;
use _support::Unparse;
use _support::preserves;
use preserves::Domain;
use preserves::ValueImpl;

/* SCHEMA TYPE: schema.AtomKind */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum AtomKind {
    Boolean,
    Double,
    SignedInteger,
    String,
    ByteString,
    Symbol
}

fn read_atom_kind_boolean<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<AtomKind> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "Boolean" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.AtomKind::Boolean"))
        }
    }
    let _tmp0 = ();
    Ok(AtomKind::Boolean)
}

fn read_atom_kind_double<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<AtomKind> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "Double" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.AtomKind::Double"))
        }
    }
    let _tmp0 = ();
    Ok(AtomKind::Double)
}

fn read_atom_kind_signed_integer<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<AtomKind> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "SignedInteger" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.AtomKind::SignedInteger"))
        }
    }
    let _tmp0 = ();
    Ok(AtomKind::SignedInteger)
}

fn read_atom_kind_string<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<AtomKind> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "String" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.AtomKind::String"))
        }
    }
    let _tmp0 = ();
    Ok(AtomKind::String)
}

fn read_atom_kind_byte_string<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<AtomKind> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "ByteString" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.AtomKind::ByteString"))
        }
    }
    let _tmp0 = ();
    Ok(AtomKind::ByteString)
}

fn read_atom_kind_symbol<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<AtomKind> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "Symbol" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.AtomKind::Symbol"))
        }
    }
    let _tmp0 = ();
    Ok(AtomKind::Symbol)
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for AtomKind {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_atom_kind_boolean(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_atom_kind_double(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_atom_kind_signed_integer(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_atom_kind_string(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_atom_kind_byte_string(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_atom_kind_symbol(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.AtomKind"))
    }
}

fn parse_atom_kind_boolean<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<AtomKind> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_0_BOOLEAN { return Err(_support::SyntaxError::new(None, "schema.AtomKind::Boolean")); }
    let _tmp0 = ();
    Ok(AtomKind::Boolean)
}

fn parse_atom_kind_double<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<AtomKind> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_1_DOUBLE { return Err(_support::SyntaxError::new(None, "schema.AtomKind::Double")); }
    let _tmp0 = ();
    Ok(AtomKind::Double)
}

fn parse_atom_kind_signed_integer<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<AtomKind> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_2_SIGNED_INTEGER { return Err(_support::SyntaxError::new(None, "schema.AtomKind::SignedInteger")); }
    let _tmp0 = ();
    Ok(AtomKind::SignedInteger)
}

fn parse_atom_kind_string<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<AtomKind> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_3_STRING { return Err(_support::SyntaxError::new(None, "schema.AtomKind::String")); }
    let _tmp0 = ();
    Ok(AtomKind::String)
}

fn parse_atom_kind_byte_string<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<AtomKind> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_4_BYTE_STRING { return Err(_support::SyntaxError::new(None, "schema.AtomKind::ByteString")); }
    let _tmp0 = ();
    Ok(AtomKind::ByteString)
}

fn parse_atom_kind_symbol<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<AtomKind> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_5_SYMBOL { return Err(_support::SyntaxError::new(None, "schema.AtomKind::Symbol")); }
    let _tmp0 = ();
    Ok(AtomKind::Symbol)
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for AtomKind {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_atom_kind_boolean(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_atom_kind_double(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_atom_kind_signed_integer(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_atom_kind_string(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_atom_kind_byte_string(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_atom_kind_symbol(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.AtomKind"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for AtomKind {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            AtomKind::Boolean => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_0_BOOLEAN).clone(),
            AtomKind::Double => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_1_DOUBLE).clone(),
            AtomKind::SignedInteger => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_2_SIGNED_INTEGER).clone(),
            AtomKind::String => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_3_STRING).clone(),
            AtomKind::ByteString => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_4_BYTE_STRING).clone(),
            AtomKind::Symbol => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_5_SYMBOL).clone(),
        }
    }
}

/* SCHEMA TYPE: schema.Binding */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Binding<_D: preserves::Domain = preserves::IOValue> {
    pub name: std::string::String,
    pub pattern: std::boxed::Box<SimplePattern<_D>>
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Binding<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_record()?;
        let mut _tmp0 = _support::B::Type::default();
        _tmp0.shift(Some(_support::B::Item::RecordLabel));
        r.boundary(&_tmp0)?;
        match r.next_full_token()? {
            preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "named" => {}
            _ => {
                return Err(_support::SyntaxError::new(None, "schema.Binding"))
            }
        }
        let _tmp1 = ();
        _tmp0.shift(Some(_support::B::Item::RecordField));
        r.boundary(&_tmp0)?;
        let _tmp2 = r.next_symbol()?.into_owned();
        _tmp0.shift(Some(_support::B::Item::RecordField));
        r.boundary(&_tmp0)?;
        let _tmp3 = SimplePattern::deserialize(r, _dec)?;
        r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
        Ok(Binding {name: _tmp2, pattern: std::boxed::Box::new(_tmp3)})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Binding<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.Binding"))?}
        let _tmp0 = &value.label();
        let mut _tmp1 = value.iter();
        if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_6_NAMED { return Err(_support::SyntaxError::new(None, "schema.Binding")); }
        let _tmp2 = ();
        let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Binding"))?;
        let _tmp4 = _support::_expect(_tmp3.to_symbol())?.into_owned();
        let _tmp5 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Binding"))?;
        let _tmp6 = SimplePattern::parse(_ctxt, &_tmp5)?;
        Ok(Binding {name: _tmp4, pattern: std::boxed::Box::new(_tmp6)})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Binding<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Binding {name: _tmp0, pattern: _tmp1} = self;
        {
            let mut _tmp2 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_6_NAMED).clone()]);
            _tmp2._vec_mut().push(preserves::Value::new(preserves::Symbol::new(_tmp0.clone())));
            _tmp2._vec_mut().push(_tmp1.as_ref().unparse(_ctxt));
            preserves::Value::new(_tmp2)
        }
    }
}

/* SCHEMA TYPE: schema.Bundle */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Bundle<_D: preserves::Domain = preserves::IOValue> {
    pub modules: Modules<_D>
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Bundle<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_record()?;
        let mut _tmp0 = _support::B::Type::default();
        _tmp0.shift(Some(_support::B::Item::RecordLabel));
        r.boundary(&_tmp0)?;
        match r.next_full_token()? {
            preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "bundle" => {}
            _ => {
                return Err(_support::SyntaxError::new(None, "schema.Bundle"))
            }
        }
        let _tmp1 = ();
        _tmp0.shift(Some(_support::B::Item::RecordField));
        r.boundary(&_tmp0)?;
        let _tmp2 = Modules::deserialize(r, _dec)?;
        r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
        Ok(Bundle {modules: _tmp2})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Bundle<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.Bundle"))?}
        let _tmp0 = &value.label();
        let mut _tmp1 = value.iter();
        if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_7_BUNDLE { return Err(_support::SyntaxError::new(None, "schema.Bundle")); }
        let _tmp2 = ();
        let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Bundle"))?;
        let _tmp4 = Modules::parse(_ctxt, &_tmp3)?;
        Ok(Bundle {modules: _tmp4})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Bundle<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Bundle {modules: _tmp0} = self;
        {
            let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_7_BUNDLE).clone()]);
            _tmp1._vec_mut().push(_tmp0.unparse(_ctxt));
            preserves::Value::new(_tmp1)
        }
    }
}

/* SCHEMA TYPE: schema.CompoundPattern */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum CompoundPattern<_D: preserves::Domain = preserves::IOValue> {
    Rec {
        label: std::boxed::Box<NamedPattern<_D>>,
        fields: std::boxed::Box<NamedPattern<_D>>
    },
    Tuple {
        patterns: std::vec::Vec<NamedPattern<_D>>
    },
    TuplePrefix {
        fixed: std::vec::Vec<NamedPattern<_D>>,
        variable: std::boxed::Box<NamedSimplePattern<_D>>
    },
    Dict {
        entries: DictionaryEntries<_D>
    }
}

fn read_compound_pattern_rec<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<CompoundPattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "rec" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::rec"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = NamedPattern::deserialize(r, _dec)?;
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp3 = NamedPattern::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(CompoundPattern::Rec {label: std::boxed::Box::new(_tmp2), fields: std::boxed::Box::new(_tmp3)})
}

fn read_compound_pattern_tuple<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<CompoundPattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "tuple" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::tuple"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    r.open_sequence()?;
    let mut _tmp4 = _support::B::Type::default();
    let mut _tmp3 = std::vec::Vec::new();
    while !r.close_compound(&mut _tmp4, &_support::B::Item::SequenceValue)? {
        let _tmp5 = NamedPattern::deserialize(r, _dec)?;
        _tmp3.push(_tmp5);
    }
    let _tmp2 = _tmp3;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(CompoundPattern::Tuple {patterns: _tmp2})
}

fn read_compound_pattern_tuple_prefix<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<CompoundPattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "tuplePrefix" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::tuplePrefix"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    r.open_sequence()?;
    let mut _tmp4 = _support::B::Type::default();
    let mut _tmp3 = std::vec::Vec::new();
    while !r.close_compound(&mut _tmp4, &_support::B::Item::SequenceValue)? {
        let _tmp5 = NamedPattern::deserialize(r, _dec)?;
        _tmp3.push(_tmp5);
    }
    let _tmp2 = _tmp3;
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp6 = NamedSimplePattern::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(CompoundPattern::TuplePrefix {fixed: _tmp2, variable: std::boxed::Box::new(_tmp6)})
}

fn read_compound_pattern_dict<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<CompoundPattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "dict" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::dict"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = DictionaryEntries::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(CompoundPattern::Dict {entries: _tmp2})
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for CompoundPattern<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_compound_pattern_rec(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_compound_pattern_tuple(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_compound_pattern_tuple_prefix(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_compound_pattern_dict(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.CompoundPattern"))
    }
}

fn parse_compound_pattern_rec<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<CompoundPattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.CompoundPattern::rec"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_8_REC { return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::rec")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.CompoundPattern::rec"))?;
    let _tmp4 = NamedPattern::parse(_ctxt, &_tmp3)?;
    let _tmp5 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.CompoundPattern::rec"))?;
    let _tmp6 = NamedPattern::parse(_ctxt, &_tmp5)?;
    Ok(CompoundPattern::Rec {label: std::boxed::Box::new(_tmp4), fields: std::boxed::Box::new(_tmp6)})
}

fn parse_compound_pattern_tuple<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<CompoundPattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.CompoundPattern::tuple"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_9_TUPLE { return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::tuple")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.CompoundPattern::tuple"))?;
    let mut _tmp5 = _support::_expect(_tmp3.to_sequence())?;
    let mut _tmp4 = std::vec::Vec::new();
    for _tmp6 in _tmp5 {
        let _tmp7 = NamedPattern::parse(_ctxt, &_tmp6)?;
        _tmp4.push(_tmp7);
    }
    Ok(CompoundPattern::Tuple {patterns: _tmp4})
}

fn parse_compound_pattern_tuple_prefix<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<CompoundPattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.CompoundPattern::tuplePrefix"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_10_TUPLE_PREFIX { return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::tuplePrefix")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.CompoundPattern::tuplePrefix"))?;
    let mut _tmp5 = _support::_expect(_tmp3.to_sequence())?;
    let mut _tmp4 = std::vec::Vec::new();
    for _tmp6 in _tmp5 {
        let _tmp7 = NamedPattern::parse(_ctxt, &_tmp6)?;
        _tmp4.push(_tmp7);
    }
    let _tmp8 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.CompoundPattern::tuplePrefix"))?;
    let _tmp9 = NamedSimplePattern::parse(_ctxt, &_tmp8)?;
    Ok(CompoundPattern::TuplePrefix {fixed: _tmp4, variable: std::boxed::Box::new(_tmp9)})
}

fn parse_compound_pattern_dict<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<CompoundPattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.CompoundPattern::dict"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_11_DICT { return Err(_support::SyntaxError::new(None, "schema.CompoundPattern::dict")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.CompoundPattern::dict"))?;
    let _tmp4 = DictionaryEntries::parse(_ctxt, &_tmp3)?;
    Ok(CompoundPattern::Dict {entries: _tmp4})
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for CompoundPattern<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_compound_pattern_rec(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_compound_pattern_tuple(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_compound_pattern_tuple_prefix(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_compound_pattern_dict(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.CompoundPattern"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for CompoundPattern<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            CompoundPattern::Rec {label: _tmp0, fields: _tmp1} => {
                let mut _tmp2 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_8_REC).clone()]);
                _tmp2._vec_mut().push(_tmp0.as_ref().unparse(_ctxt));
                _tmp2._vec_mut().push(_tmp1.as_ref().unparse(_ctxt));
                preserves::Value::new(_tmp2)
            },
            CompoundPattern::Tuple {patterns: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_9_TUPLE).clone()]);
                _tmp1._vec_mut().push(
                    {
                        let mut _tmp2 = std::vec::Vec::<preserves::Value<_D>>::new();
                        for _tmp3 in _tmp0 {
                            _tmp2.push(_tmp3.unparse(_ctxt));
                        }
                        preserves::Value::new(_tmp2)
                    }
                );
                preserves::Value::new(_tmp1)
            },
            CompoundPattern::TuplePrefix {fixed: _tmp0, variable: _tmp1} => {
                let mut _tmp2 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_10_TUPLE_PREFIX).clone()]);
                _tmp2._vec_mut().push(
                    {
                        let mut _tmp3 = std::vec::Vec::<preserves::Value<_D>>::new();
                        for _tmp4 in _tmp0 {
                            _tmp3.push(_tmp4.unparse(_ctxt));
                        }
                        preserves::Value::new(_tmp3)
                    }
                );
                _tmp2._vec_mut().push(_tmp1.as_ref().unparse(_ctxt));
                preserves::Value::new(_tmp2)
            },
            CompoundPattern::Dict {entries: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_11_DICT).clone()]);
                _tmp1._vec_mut().push(_tmp0.unparse(_ctxt));
                preserves::Value::new(_tmp1)
            },
        }
    }
}

/* SCHEMA TYPE: schema.Definition */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum Definition<_D: preserves::Domain = preserves::IOValue> {
    Or {
        pattern_0: std::boxed::Box<NamedAlternative<_D>>,
        pattern_1: std::boxed::Box<NamedAlternative<_D>>,
        pattern_n: std::vec::Vec<NamedAlternative<_D>>
    },
    And {
        pattern_0: std::boxed::Box<NamedPattern<_D>>,
        pattern_1: std::boxed::Box<NamedPattern<_D>>,
        pattern_n: std::vec::Vec<NamedPattern<_D>>
    },
    Pattern(std::boxed::Box<Pattern<_D>>)
}

fn read_definition_or<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Definition<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "or" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.Definition::or"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    r.open_sequence()?;
    let mut _tmp2 = _support::B::Type::default();
    _tmp2.shift(Some(_support::B::Item::SequenceValue));
    r.boundary(&_tmp2)?;
    let _tmp3 = NamedAlternative::deserialize(r, _dec)?;
    _tmp2.shift(Some(_support::B::Item::SequenceValue));
    r.boundary(&_tmp2)?;
    let _tmp4 = NamedAlternative::deserialize(r, _dec)?;
    let mut _tmp6 = std::vec::Vec::new();
    while !r.close_compound(&mut _tmp2, &_support::B::Item::SequenceValue)? {
        let _tmp7 = NamedAlternative::deserialize(r, _dec)?;
        _tmp6.push(_tmp7);
    }
    let _tmp5 = _tmp6;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(Definition::Or {
        pattern_0: std::boxed::Box::new(_tmp3),
        pattern_1: std::boxed::Box::new(_tmp4),
        pattern_n: _tmp5
    })
}

fn read_definition_and<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Definition<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "and" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.Definition::and"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    r.open_sequence()?;
    let mut _tmp2 = _support::B::Type::default();
    _tmp2.shift(Some(_support::B::Item::SequenceValue));
    r.boundary(&_tmp2)?;
    let _tmp3 = NamedPattern::deserialize(r, _dec)?;
    _tmp2.shift(Some(_support::B::Item::SequenceValue));
    r.boundary(&_tmp2)?;
    let _tmp4 = NamedPattern::deserialize(r, _dec)?;
    let mut _tmp6 = std::vec::Vec::new();
    while !r.close_compound(&mut _tmp2, &_support::B::Item::SequenceValue)? {
        let _tmp7 = NamedPattern::deserialize(r, _dec)?;
        _tmp6.push(_tmp7);
    }
    let _tmp5 = _tmp6;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(Definition::And {
        pattern_0: std::boxed::Box::new(_tmp3),
        pattern_1: std::boxed::Box::new(_tmp4),
        pattern_n: _tmp5
    })
}

fn read_definition_pattern<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Definition<_D>> {
    let _tmp0 = Pattern::deserialize(r, _dec)?;
    Ok(Definition::Pattern(std::boxed::Box::new(_tmp0)))
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Definition<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_definition_or(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_definition_and(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_definition_pattern(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.Definition"))
    }
}

fn parse_definition_or<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Definition<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.Definition::or"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_12_OR { return Err(_support::SyntaxError::new(None, "schema.Definition::or")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Definition::or"))?;
    let mut _tmp4 = _support::_expect(_tmp3.to_sequence())?;
    let _tmp5 = &_tmp4.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Definition::or"))?;
    let _tmp6 = NamedAlternative::parse(_ctxt, &_tmp5)?;
    let _tmp7 = &_tmp4.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Definition::or"))?;
    let _tmp8 = NamedAlternative::parse(_ctxt, &_tmp7)?;
    let mut _tmp9 = std::vec::Vec::new();
    for _tmp10 in _tmp4 {
        let _tmp11 = NamedAlternative::parse(_ctxt, &_tmp10)?;
        _tmp9.push(_tmp11);
    }
    Ok(Definition::Or {
        pattern_0: std::boxed::Box::new(_tmp6),
        pattern_1: std::boxed::Box::new(_tmp8),
        pattern_n: _tmp9
    })
}

fn parse_definition_and<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Definition<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.Definition::and"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_13_AND { return Err(_support::SyntaxError::new(None, "schema.Definition::and")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Definition::and"))?;
    let mut _tmp4 = _support::_expect(_tmp3.to_sequence())?;
    let _tmp5 = &_tmp4.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Definition::and"))?;
    let _tmp6 = NamedPattern::parse(_ctxt, &_tmp5)?;
    let _tmp7 = &_tmp4.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Definition::and"))?;
    let _tmp8 = NamedPattern::parse(_ctxt, &_tmp7)?;
    let mut _tmp9 = std::vec::Vec::new();
    for _tmp10 in _tmp4 {
        let _tmp11 = NamedPattern::parse(_ctxt, &_tmp10)?;
        _tmp9.push(_tmp11);
    }
    Ok(Definition::And {
        pattern_0: std::boxed::Box::new(_tmp6),
        pattern_1: std::boxed::Box::new(_tmp8),
        pattern_n: _tmp9
    })
}

fn parse_definition_pattern<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Definition<_D>> {
    let _tmp0 = Pattern::parse(_ctxt, &value)?;
    Ok(Definition::Pattern(std::boxed::Box::new(_tmp0)))
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Definition<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_definition_or(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_definition_and(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_definition_pattern(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.Definition"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Definition<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            Definition::Or {pattern_0: _tmp0, pattern_1: _tmp1, pattern_n: _tmp2} => {
                let mut _tmp3 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_12_OR).clone()]);
                _tmp3._vec_mut().push(
                    {
                        let mut _tmp4 = std::vec::Vec::<preserves::Value<_D>>::new();
                        _tmp4.push(_tmp0.as_ref().unparse(_ctxt));
                        _tmp4.push(_tmp1.as_ref().unparse(_ctxt));
                        for _tmp5 in _tmp2 {
                            _tmp4.push(_tmp5.unparse(_ctxt));
                        }
                        preserves::Value::new(_tmp4)
                    }
                );
                preserves::Value::new(_tmp3)
            },
            Definition::And {pattern_0: _tmp0, pattern_1: _tmp1, pattern_n: _tmp2} => {
                let mut _tmp3 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_13_AND).clone()]);
                _tmp3._vec_mut().push(
                    {
                        let mut _tmp4 = std::vec::Vec::<preserves::Value<_D>>::new();
                        _tmp4.push(_tmp0.as_ref().unparse(_ctxt));
                        _tmp4.push(_tmp1.as_ref().unparse(_ctxt));
                        for _tmp5 in _tmp2 {
                            _tmp4.push(_tmp5.unparse(_ctxt));
                        }
                        preserves::Value::new(_tmp4)
                    }
                );
                preserves::Value::new(_tmp3)
            },
            Definition::Pattern(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
        }
    }
}

/* SCHEMA TYPE: schema.Definitions */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Definitions<_D: preserves::Domain = preserves::IOValue>(pub preserves::Map<std::string::String, Definition<_D>>);

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Definitions<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_dictionary()?;
        let mut _tmp2 = _support::B::Type::default();
        let mut _tmp1 = preserves::Map::new();
        while !r.close_compound(&mut _tmp2, &_support::B::Item::DictionaryKey)? {
            let _tmp3 = r.next_symbol()?.into_owned();
            _tmp2.shift(Some(_support::B::Item::DictionaryValue));
            r.boundary(&_tmp2)?;
            let _tmp4 = Definition::deserialize(r, _dec)?;
            _tmp1.insert(_tmp3, _tmp4);
        }
        let _tmp0 = _tmp1;
        Ok(Definitions(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Definitions<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        let mut _tmp0 = preserves::Map::new();
        if !value.is_dictionary() {Err(_support::SyntaxError::new(None, "schema.Definitions"))?}
        for (_tmp1, _tmp2) in value.entries() {
            let _tmp3 = _support::_expect(_tmp1.to_symbol())?.into_owned();
            let _tmp4 = Definition::parse(_ctxt, &_tmp2)?;
            _tmp0.insert(_tmp3, _tmp4);
        }
        Ok(Definitions(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Definitions<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Definitions(_tmp0) = self;
        preserves::Value::new(_tmp0.iter().map(|(_tmp1, _tmp2)| (
            preserves::Value::new(preserves::Symbol::new(_tmp1.clone())),
            _tmp2.unparse(_ctxt)
        )).collect::<preserves::Map<_,_>>())
    }
}

/* SCHEMA TYPE: schema.DictionaryEntries */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct DictionaryEntries<_D: preserves::Domain = preserves::IOValue>(pub preserves::Map<preserves::Value<_D>, NamedSimplePattern<_D>>);

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for DictionaryEntries<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_dictionary()?;
        let mut _tmp2 = _support::B::Type::default();
        let mut _tmp1 = preserves::Map::new();
        while !r.close_compound(&mut _tmp2, &_support::B::Item::DictionaryKey)? {
            let _tmp3 = <R::ValueReader<_D> as preserves::ValueReader<_D>>::read(r, true, _dec)?;
            _tmp2.shift(Some(_support::B::Item::DictionaryValue));
            r.boundary(&_tmp2)?;
            let _tmp4 = NamedSimplePattern::deserialize(r, _dec)?;
            _tmp1.insert(_tmp3, _tmp4);
        }
        let _tmp0 = _tmp1;
        Ok(DictionaryEntries(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for DictionaryEntries<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        let mut _tmp0 = preserves::Map::new();
        if !value.is_dictionary() {Err(_support::SyntaxError::new(None, "schema.DictionaryEntries"))?}
        for (_tmp1, _tmp2) in value.entries() {
            let _tmp3 = _tmp1;
            let _tmp4 = NamedSimplePattern::parse(_ctxt, &_tmp2)?;
            _tmp0.insert(_tmp3.clone(), _tmp4);
        }
        Ok(DictionaryEntries(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for DictionaryEntries<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let DictionaryEntries(_tmp0) = self;
        preserves::Value::new(_tmp0.iter().map(|(_tmp1, _tmp2)| (_tmp1.clone(), _tmp2.unparse(_ctxt))).collect::<preserves::Map<_,_>>())
    }
}

/* SCHEMA TYPE: schema.EmbeddedTypeName */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum EmbeddedTypeName {
    False,
    Ref(Ref)
}

fn read_embedded_type_name_false<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<EmbeddedTypeName> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Boolean(w)) if !w => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.EmbeddedTypeName::false"))
        }
    }
    let _tmp0 = ();
    Ok(EmbeddedTypeName::False)
}

fn read_embedded_type_name_ref<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<EmbeddedTypeName> {
    let _tmp0 = Ref::deserialize(r, _dec)?;
    Ok(EmbeddedTypeName::Ref(_tmp0))
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for EmbeddedTypeName {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_embedded_type_name_false(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_embedded_type_name_ref(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.EmbeddedTypeName"))
    }
}

fn parse_embedded_type_name_false<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<EmbeddedTypeName> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_14_FALSE { return Err(_support::SyntaxError::new(None, "schema.EmbeddedTypeName::false")); }
    let _tmp0 = ();
    Ok(EmbeddedTypeName::False)
}

fn parse_embedded_type_name_ref<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<EmbeddedTypeName> {
    let _tmp0 = Ref::parse(_ctxt, &value)?;
    Ok(EmbeddedTypeName::Ref(_tmp0))
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for EmbeddedTypeName {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_embedded_type_name_false(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_embedded_type_name_ref(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.EmbeddedTypeName"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for EmbeddedTypeName {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            EmbeddedTypeName::False => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_14_FALSE).clone(),
            EmbeddedTypeName::Ref(_tmp0) => _tmp0.unparse(_ctxt),
        }
    }
}

/* SCHEMA TYPE: schema.ModulePath */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct ModulePath(pub std::vec::Vec<std::string::String>);

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for ModulePath {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_sequence()?;
        let mut _tmp2 = _support::B::Type::default();
        let mut _tmp1 = std::vec::Vec::new();
        while !r.close_compound(&mut _tmp2, &_support::B::Item::SequenceValue)? {
            let _tmp3 = r.next_symbol()?.into_owned();
            _tmp1.push(_tmp3);
        }
        let _tmp0 = _tmp1;
        Ok(ModulePath(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for ModulePath {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        let mut _tmp1 = _support::_expect(value.to_sequence())?;
        let mut _tmp0 = std::vec::Vec::new();
        for _tmp2 in _tmp1 {
            let _tmp3 = _support::_expect(_tmp2.to_symbol())?.into_owned();
            _tmp0.push(_tmp3);
        }
        Ok(ModulePath(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for ModulePath {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let ModulePath(_tmp0) = self;
        {
            let mut _tmp1 = std::vec::Vec::<preserves::Value<_D>>::new();
            for _tmp2 in _tmp0 {
                _tmp1.push(preserves::Value::new(preserves::Symbol::new(_tmp2.clone())));
            }
            preserves::Value::new(_tmp1)
        }
    }
}

/* SCHEMA TYPE: schema.Modules */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Modules<_D: preserves::Domain = preserves::IOValue>(pub preserves::Map<ModulePath, Schema<_D>>);

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Modules<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_dictionary()?;
        let mut _tmp2 = _support::B::Type::default();
        let mut _tmp1 = preserves::Map::new();
        while !r.close_compound(&mut _tmp2, &_support::B::Item::DictionaryKey)? {
            let _tmp3 = ModulePath::deserialize(r, _dec)?;
            _tmp2.shift(Some(_support::B::Item::DictionaryValue));
            r.boundary(&_tmp2)?;
            let _tmp4 = Schema::deserialize(r, _dec)?;
            _tmp1.insert(_tmp3, _tmp4);
        }
        let _tmp0 = _tmp1;
        Ok(Modules(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Modules<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        let mut _tmp0 = preserves::Map::new();
        if !value.is_dictionary() {Err(_support::SyntaxError::new(None, "schema.Modules"))?}
        for (_tmp1, _tmp2) in value.entries() {
            let _tmp3 = ModulePath::parse(_ctxt, &_tmp1)?;
            let _tmp4 = Schema::parse(_ctxt, &_tmp2)?;
            _tmp0.insert(_tmp3, _tmp4);
        }
        Ok(Modules(_tmp0))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Modules<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Modules(_tmp0) = self;
        preserves::Value::new(_tmp0.iter().map(|(_tmp1, _tmp2)| (_tmp1.unparse(_ctxt), _tmp2.unparse(_ctxt))).collect::<preserves::Map<_,_>>())
    }
}

/* SCHEMA TYPE: schema.NamedAlternative */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct NamedAlternative<_D: preserves::Domain = preserves::IOValue> {
    pub variant_label: std::string::String,
    pub pattern: std::boxed::Box<Pattern<_D>>
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for NamedAlternative<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_sequence()?;
        let mut _tmp0 = _support::B::Type::default();
        _tmp0.shift(Some(_support::B::Item::SequenceValue));
        r.boundary(&_tmp0)?;
        let _tmp1 = r.next_str()?.into_owned();
        _tmp0.shift(Some(_support::B::Item::SequenceValue));
        r.boundary(&_tmp0)?;
        let _tmp2 = Pattern::deserialize(r, _dec)?;
        r.discard_until_complete(_tmp0, &_support::B::Item::SequenceValue)?;
        Ok(NamedAlternative {variant_label: _tmp1, pattern: std::boxed::Box::new(_tmp2)})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for NamedAlternative<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        let mut _tmp0 = _support::_expect(value.to_sequence())?;
        let _tmp1 = &_tmp0.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.NamedAlternative"))?;
        let _tmp2 = _support::_expect(_tmp1.to_str())?.into_owned();
        let _tmp3 = &_tmp0.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.NamedAlternative"))?;
        let _tmp4 = Pattern::parse(_ctxt, &_tmp3)?;
        Ok(NamedAlternative {variant_label: _tmp2, pattern: std::boxed::Box::new(_tmp4)})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for NamedAlternative<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let NamedAlternative {variant_label: _tmp0, pattern: _tmp1} = self;
        {
            let mut _tmp2 = std::vec::Vec::<preserves::Value<_D>>::new();
            _tmp2.push(preserves::Value::new(_tmp0.clone()));
            _tmp2.push(_tmp1.as_ref().unparse(_ctxt));
            preserves::Value::new(_tmp2)
        }
    }
}

/* SCHEMA TYPE: schema.NamedPattern */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum NamedPattern<_D: preserves::Domain = preserves::IOValue> {
    Named(std::boxed::Box<Binding<_D>>),
    Anonymous(std::boxed::Box<Pattern<_D>>)
}

fn read_named_pattern_named<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<NamedPattern<_D>> {
    let _tmp0 = Binding::deserialize(r, _dec)?;
    Ok(NamedPattern::Named(std::boxed::Box::new(_tmp0)))
}

fn read_named_pattern_anonymous<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<NamedPattern<_D>> {
    let _tmp0 = Pattern::deserialize(r, _dec)?;
    Ok(NamedPattern::Anonymous(std::boxed::Box::new(_tmp0)))
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for NamedPattern<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_named_pattern_named(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_named_pattern_anonymous(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.NamedPattern"))
    }
}

fn parse_named_pattern_named<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<NamedPattern<_D>> {
    let _tmp0 = Binding::parse(_ctxt, &value)?;
    Ok(NamedPattern::Named(std::boxed::Box::new(_tmp0)))
}

fn parse_named_pattern_anonymous<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<NamedPattern<_D>> {
    let _tmp0 = Pattern::parse(_ctxt, &value)?;
    Ok(NamedPattern::Anonymous(std::boxed::Box::new(_tmp0)))
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for NamedPattern<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_named_pattern_named(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_named_pattern_anonymous(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.NamedPattern"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for NamedPattern<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            NamedPattern::Named(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
            NamedPattern::Anonymous(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
        }
    }
}

/* SCHEMA TYPE: schema.NamedSimplePattern */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum NamedSimplePattern<_D: preserves::Domain = preserves::IOValue> {
    Named(std::boxed::Box<Binding<_D>>),
    Anonymous(std::boxed::Box<SimplePattern<_D>>)
}

fn read_named_simple_pattern_named<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<NamedSimplePattern<_D>> {
    let _tmp0 = Binding::deserialize(r, _dec)?;
    Ok(NamedSimplePattern::Named(std::boxed::Box::new(_tmp0)))
}

fn read_named_simple_pattern_anonymous<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<NamedSimplePattern<_D>> {
    let _tmp0 = SimplePattern::deserialize(r, _dec)?;
    Ok(NamedSimplePattern::Anonymous(std::boxed::Box::new(_tmp0)))
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for NamedSimplePattern<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_named_simple_pattern_named(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_named_simple_pattern_anonymous(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.NamedSimplePattern"))
    }
}

fn parse_named_simple_pattern_named<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<NamedSimplePattern<_D>> {
    let _tmp0 = Binding::parse(_ctxt, &value)?;
    Ok(NamedSimplePattern::Named(std::boxed::Box::new(_tmp0)))
}

fn parse_named_simple_pattern_anonymous<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<NamedSimplePattern<_D>> {
    let _tmp0 = SimplePattern::parse(_ctxt, &value)?;
    Ok(NamedSimplePattern::Anonymous(std::boxed::Box::new(_tmp0)))
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for NamedSimplePattern<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_named_simple_pattern_named(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_named_simple_pattern_anonymous(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.NamedSimplePattern"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for NamedSimplePattern<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            NamedSimplePattern::Named(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
            NamedSimplePattern::Anonymous(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
        }
    }
}

/* SCHEMA TYPE: schema.Pattern */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum Pattern<_D: preserves::Domain = preserves::IOValue> {
    SimplePattern(std::boxed::Box<SimplePattern<_D>>),
    CompoundPattern(std::boxed::Box<CompoundPattern<_D>>)
}

fn read_pattern_simple_pattern<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Pattern<_D>> {
    let _tmp0 = SimplePattern::deserialize(r, _dec)?;
    Ok(Pattern::SimplePattern(std::boxed::Box::new(_tmp0)))
}

fn read_pattern_compound_pattern<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Pattern<_D>> {
    let _tmp0 = CompoundPattern::deserialize(r, _dec)?;
    Ok(Pattern::CompoundPattern(std::boxed::Box::new(_tmp0)))
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Pattern<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_pattern_simple_pattern(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_pattern_compound_pattern(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.Pattern"))
    }
}

fn parse_pattern_simple_pattern<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Pattern<_D>> {
    let _tmp0 = SimplePattern::parse(_ctxt, &value)?;
    Ok(Pattern::SimplePattern(std::boxed::Box::new(_tmp0)))
}

fn parse_pattern_compound_pattern<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Pattern<_D>> {
    let _tmp0 = CompoundPattern::parse(_ctxt, &value)?;
    Ok(Pattern::CompoundPattern(std::boxed::Box::new(_tmp0)))
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Pattern<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_pattern_simple_pattern(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_pattern_compound_pattern(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.Pattern"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Pattern<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            Pattern::SimplePattern(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
            Pattern::CompoundPattern(_tmp0) => _tmp0.as_ref().unparse(_ctxt),
        }
    }
}

/* SCHEMA TYPE: schema.Ref */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Ref {
    pub module: ModulePath,
    pub name: std::string::String
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Ref {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_record()?;
        let mut _tmp0 = _support::B::Type::default();
        _tmp0.shift(Some(_support::B::Item::RecordLabel));
        r.boundary(&_tmp0)?;
        match r.next_full_token()? {
            preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "ref" => {}
            _ => {
                return Err(_support::SyntaxError::new(None, "schema.Ref"))
            }
        }
        let _tmp1 = ();
        _tmp0.shift(Some(_support::B::Item::RecordField));
        r.boundary(&_tmp0)?;
        let _tmp2 = ModulePath::deserialize(r, _dec)?;
        _tmp0.shift(Some(_support::B::Item::RecordField));
        r.boundary(&_tmp0)?;
        let _tmp3 = r.next_symbol()?.into_owned();
        r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
        Ok(Ref {module: _tmp2, name: _tmp3})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Ref {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.Ref"))?}
        let _tmp0 = &value.label();
        let mut _tmp1 = value.iter();
        if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_15_REF { return Err(_support::SyntaxError::new(None, "schema.Ref")); }
        let _tmp2 = ();
        let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Ref"))?;
        let _tmp4 = ModulePath::parse(_ctxt, &_tmp3)?;
        let _tmp5 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Ref"))?;
        let _tmp6 = _support::_expect(_tmp5.to_symbol())?.into_owned();
        Ok(Ref {module: _tmp4, name: _tmp6})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Ref {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Ref {module: _tmp0, name: _tmp1} = self;
        {
            let mut _tmp2 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_15_REF).clone()]);
            _tmp2._vec_mut().push(_tmp0.unparse(_ctxt));
            _tmp2._vec_mut().push(preserves::Value::new(preserves::Symbol::new(_tmp1.clone())));
            preserves::Value::new(_tmp2)
        }
    }
}

/* SCHEMA TYPE: schema.Schema */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Schema<_D: preserves::Domain = preserves::IOValue> {
    pub definitions: Definitions<_D>,
    pub embedded_type: EmbeddedTypeName,
    pub version: Version
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Schema<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        r.open_record()?;
        let mut _tmp0 = _support::B::Type::default();
        _tmp0.shift(Some(_support::B::Item::RecordLabel));
        r.boundary(&_tmp0)?;
        match r.next_full_token()? {
            preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "schema" => {}
            _ => {
                return Err(_support::SyntaxError::new(None, "schema.Schema"))
            }
        }
        let _tmp1 = ();
        _tmp0.shift(Some(_support::B::Item::RecordField));
        r.boundary(&_tmp0)?;
        r.open_dictionary()?;
        let mut _tmp2 = _support::B::Type::default();
        let mut _tmp6 = None;
        let mut _tmp7 = None;
        let mut _tmp8 = None;
        let mut _tmp3 = false;
        let mut _tmp4 = false;
        let mut _tmp5 = false;
        while !r.close_compound(&mut _tmp2, &_support::B::Item::DictionaryKey)? {
            match r.next_full_token()? {
                preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "definitions" => {
                    _tmp2.shift(Some(_support::B::Item::DictionaryValue));
                    r.boundary(&_tmp2)?;
                    _tmp6 = Some(Definitions::deserialize(r, _dec)?);
                    _tmp3 = true;
                    continue;
                }
                preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "embeddedType" => {
                    _tmp2.shift(Some(_support::B::Item::DictionaryValue));
                    r.boundary(&_tmp2)?;
                    _tmp7 = Some(EmbeddedTypeName::deserialize(r, _dec)?);
                    _tmp4 = true;
                    continue;
                }
                preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "version" => {
                    _tmp2.shift(Some(_support::B::Item::DictionaryValue));
                    r.boundary(&_tmp2)?;
                    _tmp8 = Some(Version::deserialize(r, _dec)?);
                    _tmp5 = true;
                    continue;
                }
                preserves::reader::FullToken::Atom(_) => {
                    _tmp2.shift(Some(_support::B::Item::DictionaryValue));
                    r.boundary(&_tmp2)?;
                    r.skip_value()?;
                    continue;
                }
                preserves::reader::FullToken::Embedded | preserves::reader::FullToken::Compound(_) => {
                    r.skip_value()?;
                    _tmp2.shift(Some(_support::B::Item::DictionaryValue));
                    r.boundary(&_tmp2)?;
                    r.skip_value()?;
                    continue;
                }
                preserves::reader::FullToken::End => return Err(_support::SyntaxError::new(None, "schema.Schema"))
            }
        }
        if !_tmp3 { return Err(_support::SyntaxError::new(None, "schema.Schema")); }
        if !_tmp4 { return Err(_support::SyntaxError::new(None, "schema.Schema")); }
        if !_tmp5 { return Err(_support::SyntaxError::new(None, "schema.Schema")); }
        r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
        Ok(Schema {
            definitions: _tmp6.ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?,
            embedded_type: _tmp7.ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?,
            version: _tmp8.ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?
        })
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Schema<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.Schema"))?}
        let _tmp0 = &value.label();
        let mut _tmp1 = value.iter();
        if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_16_SCHEMA { return Err(_support::SyntaxError::new(None, "schema.Schema")); }
        let _tmp2 = ();
        let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?;
        let _tmp4 = _tmp3;
        let _tmp5 = &_tmp4.get(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_17_DEFINITIONS).ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?;
        let _tmp6 = Definitions::parse(_ctxt, &_tmp5)?;
        let _tmp7 = &_tmp4.get(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_18_EMBEDDED_TYPE).ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?;
        let _tmp8 = EmbeddedTypeName::parse(_ctxt, &_tmp7)?;
        let _tmp9 = &_tmp4.get(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_19_VERSION).ok_or_else(|| _support::SyntaxError::new(None, "schema.Schema"))?;
        let _tmp10 = Version::parse(_ctxt, &_tmp9)?;
        Ok(Schema {definitions: _tmp6, embedded_type: _tmp8, version: _tmp10})
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Schema<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Schema {definitions: _tmp0, embedded_type: _tmp1, version: _tmp2} = self;
        {
            let mut _tmp3 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_16_SCHEMA).clone()]);
            _tmp3._vec_mut().push(
                {
                    let mut _tmp4 = preserves::Map::<preserves::Value<_D>,preserves::Value<_D>>::new();
                    _tmp4.insert(
                        (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_17_DEFINITIONS).clone(),
                        _tmp0.unparse(_ctxt)
                    );
                    _tmp4.insert(
                        (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_18_EMBEDDED_TYPE).clone(),
                        _tmp1.unparse(_ctxt)
                    );
                    _tmp4.insert(
                        (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_19_VERSION).clone(),
                        _tmp2.unparse(_ctxt)
                    );
                    preserves::Value::new(_tmp4)
                }
            );
            preserves::Value::new(_tmp3)
        }
    }
}

/* SCHEMA TYPE: schema.SimplePattern */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub enum SimplePattern<_D: preserves::Domain = preserves::IOValue> {
    Any,
    Atom {
        atom_kind: AtomKind
    },
    Embedded {
        interface: std::boxed::Box<SimplePattern<_D>>
    },
    Lit {
        value: preserves::Value<_D>
    },
    Seqof {
        pattern: std::boxed::Box<SimplePattern<_D>>
    },
    Setof {
        pattern: std::boxed::Box<SimplePattern<_D>>
    },
    Dictof {
        key: std::boxed::Box<SimplePattern<_D>>,
        value: std::boxed::Box<SimplePattern<_D>>
    },
    Ref(Ref)
}

fn read_simple_pattern_any<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "any" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::any"))
        }
    }
    let _tmp0 = ();
    Ok(SimplePattern::Any)
}

fn read_simple_pattern_atom<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "atom" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::atom"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = AtomKind::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(SimplePattern::Atom {atom_kind: _tmp2})
}

fn read_simple_pattern_embedded<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "embedded" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::embedded"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = SimplePattern::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(SimplePattern::Embedded {interface: std::boxed::Box::new(_tmp2)})
}

fn read_simple_pattern_lit<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "lit" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::lit"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = <R::ValueReader<_D> as preserves::ValueReader<_D>>::read(r, true, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(SimplePattern::Lit {value: _tmp2})
}

fn read_simple_pattern_seqof<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "seqof" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::seqof"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = SimplePattern::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(SimplePattern::Seqof {pattern: std::boxed::Box::new(_tmp2)})
}

fn read_simple_pattern_setof<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "setof" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::setof"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = SimplePattern::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(SimplePattern::Setof {pattern: std::boxed::Box::new(_tmp2)})
}

fn read_simple_pattern_dictof<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    r.open_record()?;
    let mut _tmp0 = _support::B::Type::default();
    _tmp0.shift(Some(_support::B::Item::RecordLabel));
    r.boundary(&_tmp0)?;
    match r.next_full_token()? {
        preserves::reader::FullToken::Atom(preserves::Atom::Symbol(w)) if w == "dictof" => {}
        _ => {
            return Err(_support::SyntaxError::new(None, "schema.SimplePattern::dictof"))
        }
    }
    let _tmp1 = ();
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp2 = SimplePattern::deserialize(r, _dec)?;
    _tmp0.shift(Some(_support::B::Item::RecordField));
    r.boundary(&_tmp0)?;
    let _tmp3 = SimplePattern::deserialize(r, _dec)?;
    r.discard_until_complete(_tmp0, &_support::B::Item::RecordField)?;
    Ok(SimplePattern::Dictof {key: std::boxed::Box::new(_tmp2), value: std::boxed::Box::new(_tmp3)})
}

fn read_simple_pattern_ref<
    'de,
    R: _support::Reader<'de> + ?Sized,
    _D: _support::preserves::Domain,
    Dec: _support::preserves::DomainDecode<_D>
>(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<SimplePattern<_D>> {
    let _tmp0 = Ref::deserialize(r, _dec)?;
    Ok(SimplePattern::Ref(_tmp0))
}

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for SimplePattern<_D> {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        let _mark = r.mark()?;
        match read_simple_pattern_any(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_atom(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_embedded(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_lit(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_seqof(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_setof(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_dictof(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        match read_simple_pattern_ref(r, _dec) {Err(e) if _support::is_syntax_error(&e) => r.restore(_mark)?, result => return result }
        Err(_support::SyntaxError::new(None, "schema.SimplePattern"))
    }
}

fn parse_simple_pattern_any<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_20_ANY { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::any")); }
    let _tmp0 = ();
    Ok(SimplePattern::Any)
}

fn parse_simple_pattern_atom<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.SimplePattern::atom"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_21_ATOM { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::atom")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::atom"))?;
    let _tmp4 = AtomKind::parse(_ctxt, &_tmp3)?;
    Ok(SimplePattern::Atom {atom_kind: _tmp4})
}

fn parse_simple_pattern_embedded<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.SimplePattern::embedded"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_22_EMBEDDED { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::embedded")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::embedded"))?;
    let _tmp4 = SimplePattern::parse(_ctxt, &_tmp3)?;
    Ok(SimplePattern::Embedded {interface: std::boxed::Box::new(_tmp4)})
}

fn parse_simple_pattern_lit<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.SimplePattern::lit"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_23_LIT { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::lit")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::lit"))?;
    let _tmp4 = _tmp3;
    Ok(SimplePattern::Lit {value: _tmp4.clone()})
}

fn parse_simple_pattern_seqof<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.SimplePattern::seqof"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_24_SEQOF { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::seqof")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::seqof"))?;
    let _tmp4 = SimplePattern::parse(_ctxt, &_tmp3)?;
    Ok(SimplePattern::Seqof {pattern: std::boxed::Box::new(_tmp4)})
}

fn parse_simple_pattern_setof<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.SimplePattern::setof"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_25_SETOF { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::setof")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::setof"))?;
    let _tmp4 = SimplePattern::parse(_ctxt, &_tmp3)?;
    Ok(SimplePattern::Setof {pattern: std::boxed::Box::new(_tmp4)})
}

fn parse_simple_pattern_dictof<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    if !value.is_record() {Err(_support::SyntaxError::new(None, "schema.SimplePattern::dictof"))?}
    let _tmp0 = &value.label();
    let mut _tmp1 = value.iter();
    if _tmp0 != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_26_DICTOF { return Err(_support::SyntaxError::new(None, "schema.SimplePattern::dictof")); }
    let _tmp2 = ();
    let _tmp3 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::dictof"))?;
    let _tmp4 = SimplePattern::parse(_ctxt, &_tmp3)?;
    let _tmp5 = &_tmp1.next().ok_or_else(|| _support::SyntaxError::new(None, "schema.SimplePattern::dictof"))?;
    let _tmp6 = SimplePattern::parse(_ctxt, &_tmp5)?;
    Ok(SimplePattern::Dictof {key: std::boxed::Box::new(_tmp4), value: std::boxed::Box::new(_tmp6)})
}

fn parse_simple_pattern_ref<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a>(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<SimplePattern<_D>> {
    let _tmp0 = Ref::parse(_ctxt, &value)?;
    Ok(SimplePattern::Ref(_tmp0))
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for SimplePattern<_D> {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if let Ok(r) = parse_simple_pattern_any(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_atom(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_embedded(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_lit(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_seqof(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_setof(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_dictof(_ctxt, value) { return Ok(r); }
        if let Ok(r) = parse_simple_pattern_ref(_ctxt, value) { return Ok(r); }
        Err(_support::SyntaxError::new(None, "schema.SimplePattern"))
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for SimplePattern<_D> {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        match self {
            SimplePattern::Any => (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_20_ANY).clone(),
            SimplePattern::Atom {atom_kind: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_21_ATOM).clone()]);
                _tmp1._vec_mut().push(_tmp0.unparse(_ctxt));
                preserves::Value::new(_tmp1)
            },
            SimplePattern::Embedded {interface: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_22_EMBEDDED).clone()]);
                _tmp1._vec_mut().push(_tmp0.as_ref().unparse(_ctxt));
                preserves::Value::new(_tmp1)
            },
            SimplePattern::Lit {value: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_23_LIT).clone()]);
                _tmp1._vec_mut().push(_tmp0.clone());
                preserves::Value::new(_tmp1)
            },
            SimplePattern::Seqof {pattern: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_24_SEQOF).clone()]);
                _tmp1._vec_mut().push(_tmp0.as_ref().unparse(_ctxt));
                preserves::Value::new(_tmp1)
            },
            SimplePattern::Setof {pattern: _tmp0} => {
                let mut _tmp1 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_25_SETOF).clone()]);
                _tmp1._vec_mut().push(_tmp0.as_ref().unparse(_ctxt));
                preserves::Value::new(_tmp1)
            },
            SimplePattern::Dictof {key: _tmp0, value: _tmp1} => {
                let mut _tmp2 = preserves::Record::_from_vec(vec![(&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_26_DICTOF).clone()]);
                _tmp2._vec_mut().push(_tmp0.as_ref().unparse(_ctxt));
                _tmp2._vec_mut().push(_tmp1.as_ref().unparse(_ctxt));
                preserves::Value::new(_tmp2)
            },
            SimplePattern::Ref(_tmp0) => _tmp0.unparse(_ctxt),
        }
    }
}

/* SCHEMA TYPE: schema.Version */
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Hash)]
pub struct Version;

impl<_D: _support::preserves::Domain> _support::Deserialize<_D> for Version {
    fn deserialize<
        'de,
        R: _support::Reader<'de> + ?Sized,
        Dec: _support::preserves::DomainDecode<_D>
    >(r: &mut R, _dec: &mut Dec) -> _support::ReaderResult<Self> {
        match r.next_full_token()? {
            preserves::reader::FullToken::Atom(preserves::Atom::SignedInteger(w)) if *w == (1).into() => {}
            _ => {
                return Err(_support::SyntaxError::new(None, "schema.Version"))
            }
        }
        let _tmp0 = ();
        Ok(Version)
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Parse<_L, _D> for Version {
    fn parse(_ctxt: _L, value: &preserves::Value<_D>) -> _support::ReaderResult<Self> {
        if value != &<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_27_1 { return Err(_support::SyntaxError::new(None, "schema.Version")); }
        let _tmp0 = ();
        Ok(Version)
    }
}

impl<'a, _L: Copy + Into<&'a crate::gen::Language<_D>>, _D: preserves::Domain + 'a> _support::Unparse<_L, _D> for Version {
    fn unparse(&self, _ctxt: _L) -> preserves::Value<_D> {
        let Version = self;
        (&<_L as Into<&'a crate::gen::Language<_D>>>::into(_ctxt).LIT_27_1).clone()
    }
}
