#![cfg_attr(rustfmt, rustfmt_skip)]

pub mod schema;

use crate::support2 as _support;
use _support::preserves2;

pub mod _literals {
    #![allow(dead_code)]
    use crate::support2 as _support;
    pub static _DATA_LIT_14_FALSE: &'static [u8] = &[128];
    pub static _VIEW_LIT_14_FALSE: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_14_FALSE) };
    pub static LIT_14_FALSE: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_14_FALSE;
    pub static _DATA_LIT_27_1: &'static [u8] = &[176, 1, 1];
    pub static _VIEW_LIT_27_1: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_27_1) };
    pub static LIT_27_1: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_27_1;
    pub static _DATA_LIT_0_BOOLEAN: &'static [u8] = &[179, 7, 66, 111, 111, 108, 101, 97, 110];
    pub static _VIEW_LIT_0_BOOLEAN: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_0_BOOLEAN) };
    pub static LIT_0_BOOLEAN: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_0_BOOLEAN;
    pub static _DATA_LIT_4_BYTE_STRING: &'static [u8] = &[179, 10, 66, 121, 116, 101, 83, 116, 114, 105, 110, 103];
    pub static _VIEW_LIT_4_BYTE_STRING: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_4_BYTE_STRING) };
    pub static LIT_4_BYTE_STRING: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_4_BYTE_STRING;
    pub static _DATA_LIT_1_DOUBLE: &'static [u8] = &[179, 6, 68, 111, 117, 98, 108, 101];
    pub static _VIEW_LIT_1_DOUBLE: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_1_DOUBLE) };
    pub static LIT_1_DOUBLE: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_1_DOUBLE;
    pub static _DATA_LIT_2_SIGNED_INTEGER: &'static [u8] = &[179, 13, 83, 105, 103, 110, 101, 100, 73, 110, 116, 101, 103, 101, 114];
    pub static _VIEW_LIT_2_SIGNED_INTEGER: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_2_SIGNED_INTEGER) };
    pub static LIT_2_SIGNED_INTEGER: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_2_SIGNED_INTEGER;
    pub static _DATA_LIT_3_STRING: &'static [u8] = &[179, 6, 83, 116, 114, 105, 110, 103];
    pub static _VIEW_LIT_3_STRING: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_3_STRING) };
    pub static LIT_3_STRING: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_3_STRING;
    pub static _DATA_LIT_5_SYMBOL: &'static [u8] = &[179, 6, 83, 121, 109, 98, 111, 108];
    pub static _VIEW_LIT_5_SYMBOL: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_5_SYMBOL) };
    pub static LIT_5_SYMBOL: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_5_SYMBOL;
    pub static _DATA_LIT_13_AND: &'static [u8] = &[179, 3, 97, 110, 100];
    pub static _VIEW_LIT_13_AND: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_13_AND) };
    pub static LIT_13_AND: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_13_AND;
    pub static _DATA_LIT_20_ANY: &'static [u8] = &[179, 3, 97, 110, 121];
    pub static _VIEW_LIT_20_ANY: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_20_ANY) };
    pub static LIT_20_ANY: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_20_ANY;
    pub static _DATA_LIT_21_ATOM: &'static [u8] = &[179, 4, 97, 116, 111, 109];
    pub static _VIEW_LIT_21_ATOM: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_21_ATOM) };
    pub static LIT_21_ATOM: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_21_ATOM;
    pub static _DATA_LIT_7_BUNDLE: &'static [u8] = &[179, 6, 98, 117, 110, 100, 108, 101];
    pub static _VIEW_LIT_7_BUNDLE: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_7_BUNDLE) };
    pub static LIT_7_BUNDLE: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_7_BUNDLE;
    pub static _DATA_LIT_17_DEFINITIONS: &'static [u8] = &[179, 11, 100, 101, 102, 105, 110, 105, 116, 105, 111, 110, 115];
    pub static _VIEW_LIT_17_DEFINITIONS: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_17_DEFINITIONS) };
    pub static LIT_17_DEFINITIONS: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_17_DEFINITIONS;
    pub static _DATA_LIT_11_DICT: &'static [u8] = &[179, 4, 100, 105, 99, 116];
    pub static _VIEW_LIT_11_DICT: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_11_DICT) };
    pub static LIT_11_DICT: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_11_DICT;
    pub static _DATA_LIT_26_DICTOF: &'static [u8] = &[179, 6, 100, 105, 99, 116, 111, 102];
    pub static _VIEW_LIT_26_DICTOF: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_26_DICTOF) };
    pub static LIT_26_DICTOF: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_26_DICTOF;
    pub static _DATA_LIT_22_EMBEDDED: &'static [u8] = &[179, 8, 101, 109, 98, 101, 100, 100, 101, 100];
    pub static _VIEW_LIT_22_EMBEDDED: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_22_EMBEDDED) };
    pub static LIT_22_EMBEDDED: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_22_EMBEDDED;
    pub static _DATA_LIT_18_EMBEDDED_TYPE: &'static [u8] = &[179, 12, 101, 109, 98, 101, 100, 100, 101, 100, 84, 121, 112, 101];
    pub static _VIEW_LIT_18_EMBEDDED_TYPE: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_18_EMBEDDED_TYPE) };
    pub static LIT_18_EMBEDDED_TYPE: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_18_EMBEDDED_TYPE;
    pub static _DATA_LIT_23_LIT: &'static [u8] = &[179, 3, 108, 105, 116];
    pub static _VIEW_LIT_23_LIT: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_23_LIT) };
    pub static LIT_23_LIT: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_23_LIT;
    pub static _DATA_LIT_6_NAMED: &'static [u8] = &[179, 5, 110, 97, 109, 101, 100];
    pub static _VIEW_LIT_6_NAMED: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_6_NAMED) };
    pub static LIT_6_NAMED: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_6_NAMED;
    pub static _DATA_LIT_12_OR: &'static [u8] = &[179, 2, 111, 114];
    pub static _VIEW_LIT_12_OR: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_12_OR) };
    pub static LIT_12_OR: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_12_OR;
    pub static _DATA_LIT_8_REC: &'static [u8] = &[179, 3, 114, 101, 99];
    pub static _VIEW_LIT_8_REC: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_8_REC) };
    pub static LIT_8_REC: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_8_REC;
    pub static _DATA_LIT_15_REF: &'static [u8] = &[179, 3, 114, 101, 102];
    pub static _VIEW_LIT_15_REF: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_15_REF) };
    pub static LIT_15_REF: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_15_REF;
    pub static _DATA_LIT_16_SCHEMA: &'static [u8] = &[179, 6, 115, 99, 104, 101, 109, 97];
    pub static _VIEW_LIT_16_SCHEMA: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_16_SCHEMA) };
    pub static LIT_16_SCHEMA: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_16_SCHEMA;
    pub static _DATA_LIT_24_SEQOF: &'static [u8] = &[179, 5, 115, 101, 113, 111, 102];
    pub static _VIEW_LIT_24_SEQOF: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_24_SEQOF) };
    pub static LIT_24_SEQOF: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_24_SEQOF;
    pub static _DATA_LIT_25_SETOF: &'static [u8] = &[179, 5, 115, 101, 116, 111, 102];
    pub static _VIEW_LIT_25_SETOF: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_25_SETOF) };
    pub static LIT_25_SETOF: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_25_SETOF;
    pub static _DATA_LIT_9_TUPLE: &'static [u8] = &[179, 5, 116, 117, 112, 108, 101];
    pub static _VIEW_LIT_9_TUPLE: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_9_TUPLE) };
    pub static LIT_9_TUPLE: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_9_TUPLE;
    pub static _DATA_LIT_10_TUPLE_PREFIX: &'static [u8] = &[179, 11, 116, 117, 112, 108, 101, 80, 114, 101, 102, 105, 120];
    pub static _VIEW_LIT_10_TUPLE_PREFIX: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_10_TUPLE_PREFIX) };
    pub static LIT_10_TUPLE_PREFIX: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_10_TUPLE_PREFIX;
    pub static _DATA_LIT_19_VERSION: &'static [u8] = &[179, 7, 118, 101, 114, 115, 105, 111, 110];
    pub static _VIEW_LIT_19_VERSION: _support::preserves2::View<_support::preserves2::IOValue, &'static [u8]> = unsafe { _support::preserves2::View::static_unchecked(_DATA_LIT_19_VERSION) };
    pub static LIT_19_VERSION: &'static _support::preserves2::ValueObject<_support::preserves2::IOValue> = &_VIEW_LIT_19_VERSION;
}

#[allow(non_snake_case)]
pub struct Language<D: preserves2::Domain> {
    pub LIT_14_FALSE: preserves2::Value<D> /* #f */,
    pub LIT_27_1: preserves2::Value<D> /* 1 */,
    pub LIT_0_BOOLEAN: preserves2::Value<D> /* Boolean */,
    pub LIT_4_BYTE_STRING: preserves2::Value<D> /* ByteString */,
    pub LIT_1_DOUBLE: preserves2::Value<D> /* Double */,
    pub LIT_2_SIGNED_INTEGER: preserves2::Value<D> /* SignedInteger */,
    pub LIT_3_STRING: preserves2::Value<D> /* String */,
    pub LIT_5_SYMBOL: preserves2::Value<D> /* Symbol */,
    pub LIT_13_AND: preserves2::Value<D> /* and */,
    pub LIT_20_ANY: preserves2::Value<D> /* any */,
    pub LIT_21_ATOM: preserves2::Value<D> /* atom */,
    pub LIT_7_BUNDLE: preserves2::Value<D> /* bundle */,
    pub LIT_17_DEFINITIONS: preserves2::Value<D> /* definitions */,
    pub LIT_11_DICT: preserves2::Value<D> /* dict */,
    pub LIT_26_DICTOF: preserves2::Value<D> /* dictof */,
    pub LIT_22_EMBEDDED: preserves2::Value<D> /* embedded */,
    pub LIT_18_EMBEDDED_TYPE: preserves2::Value<D> /* embeddedType */,
    pub LIT_23_LIT: preserves2::Value<D> /* lit */,
    pub LIT_6_NAMED: preserves2::Value<D> /* named */,
    pub LIT_12_OR: preserves2::Value<D> /* or */,
    pub LIT_8_REC: preserves2::Value<D> /* rec */,
    pub LIT_15_REF: preserves2::Value<D> /* ref */,
    pub LIT_16_SCHEMA: preserves2::Value<D> /* schema */,
    pub LIT_24_SEQOF: preserves2::Value<D> /* seqof */,
    pub LIT_25_SETOF: preserves2::Value<D> /* setof */,
    pub LIT_9_TUPLE: preserves2::Value<D> /* tuple */,
    pub LIT_10_TUPLE_PREFIX: preserves2::Value<D> /* tuplePrefix */,
    pub LIT_19_VERSION: preserves2::Value<D> /* version */
}

impl<D: preserves2::Domain> Default for Language<D> {
    fn default() -> Self {
        Language {
            LIT_14_FALSE: /* #f */ _support::decode_lit(&[128][..]).unwrap(),
            LIT_27_1: /* 1 */ _support::decode_lit(&[176, 1, 1][..]).unwrap(),
            LIT_0_BOOLEAN: /* Boolean */ _support::decode_lit(&[179, 7, 66, 111, 111, 108, 101, 97, 110][..]).unwrap(),
            LIT_4_BYTE_STRING: /* ByteString */ _support::decode_lit(&[179, 10, 66, 121, 116, 101, 83, 116, 114, 105, 110, 103][..]).unwrap(),
            LIT_1_DOUBLE: /* Double */ _support::decode_lit(&[179, 6, 68, 111, 117, 98, 108, 101][..]).unwrap(),
            LIT_2_SIGNED_INTEGER: /* SignedInteger */ _support::decode_lit(&[179, 13, 83, 105, 103, 110, 101, 100, 73, 110, 116, 101, 103, 101, 114][..]).unwrap(),
            LIT_3_STRING: /* String */ _support::decode_lit(&[179, 6, 83, 116, 114, 105, 110, 103][..]).unwrap(),
            LIT_5_SYMBOL: /* Symbol */ _support::decode_lit(&[179, 6, 83, 121, 109, 98, 111, 108][..]).unwrap(),
            LIT_13_AND: /* and */ _support::decode_lit(&[179, 3, 97, 110, 100][..]).unwrap(),
            LIT_20_ANY: /* any */ _support::decode_lit(&[179, 3, 97, 110, 121][..]).unwrap(),
            LIT_21_ATOM: /* atom */ _support::decode_lit(&[179, 4, 97, 116, 111, 109][..]).unwrap(),
            LIT_7_BUNDLE: /* bundle */ _support::decode_lit(&[179, 6, 98, 117, 110, 100, 108, 101][..]).unwrap(),
            LIT_17_DEFINITIONS: /* definitions */ _support::decode_lit(&[179, 11, 100, 101, 102, 105, 110, 105, 116, 105, 111, 110, 115][..]).unwrap(),
            LIT_11_DICT: /* dict */ _support::decode_lit(&[179, 4, 100, 105, 99, 116][..]).unwrap(),
            LIT_26_DICTOF: /* dictof */ _support::decode_lit(&[179, 6, 100, 105, 99, 116, 111, 102][..]).unwrap(),
            LIT_22_EMBEDDED: /* embedded */ _support::decode_lit(&[179, 8, 101, 109, 98, 101, 100, 100, 101, 100][..]).unwrap(),
            LIT_18_EMBEDDED_TYPE: /* embeddedType */ _support::decode_lit(&[179, 12, 101, 109, 98, 101, 100, 100, 101, 100, 84, 121, 112, 101][..]).unwrap(),
            LIT_23_LIT: /* lit */ _support::decode_lit(&[179, 3, 108, 105, 116][..]).unwrap(),
            LIT_6_NAMED: /* named */ _support::decode_lit(&[179, 5, 110, 97, 109, 101, 100][..]).unwrap(),
            LIT_12_OR: /* or */ _support::decode_lit(&[179, 2, 111, 114][..]).unwrap(),
            LIT_8_REC: /* rec */ _support::decode_lit(&[179, 3, 114, 101, 99][..]).unwrap(),
            LIT_15_REF: /* ref */ _support::decode_lit(&[179, 3, 114, 101, 102][..]).unwrap(),
            LIT_16_SCHEMA: /* schema */ _support::decode_lit(&[179, 6, 115, 99, 104, 101, 109, 97][..]).unwrap(),
            LIT_24_SEQOF: /* seqof */ _support::decode_lit(&[179, 5, 115, 101, 113, 111, 102][..]).unwrap(),
            LIT_25_SETOF: /* setof */ _support::decode_lit(&[179, 5, 115, 101, 116, 111, 102][..]).unwrap(),
            LIT_9_TUPLE: /* tuple */ _support::decode_lit(&[179, 5, 116, 117, 112, 108, 101][..]).unwrap(),
            LIT_10_TUPLE_PREFIX: /* tuplePrefix */ _support::decode_lit(&[179, 11, 116, 117, 112, 108, 101, 80, 114, 101, 102, 105, 120][..]).unwrap(),
            LIT_19_VERSION: /* version */ _support::decode_lit(&[179, 7, 118, 101, 114, 115, 105, 111, 110][..]).unwrap()
        }
    }
}

pub fn _bundle() -> &'static [u8] {
    b"\
        \xb4\xb3\x06\x62\x75\x6e\x64\x6c\x65\xb7\xb5\xb3\x06\x73\x63\x68\
        \x65\x6d\x61\x84\xb4\xb3\x06\x73\x63\x68\x65\x6d\x61\xb7\xb3\x07\
        \x76\x65\x72\x73\x69\x6f\x6e\xb0\x01\x01\xb3\x0b\x64\x65\x66\x69\
        \x6e\x69\x74\x69\x6f\x6e\x73\xb7\xb3\x03\x52\x65\x66\xb4\xb3\x03\
        \x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\x03\x72\x65\x66\x84\xb4\
        \xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\
        \xb3\x06\x6d\x6f\x64\x75\x6c\x65\xb4\xb3\x03\x72\x65\x66\xb5\x84\
        \xb3\x0a\x4d\x6f\x64\x75\x6c\x65\x50\x61\x74\x68\x84\x84\xb4\xb3\
        \x05\x6e\x61\x6d\x65\x64\xb3\x04\x6e\x61\x6d\x65\xb4\xb3\x04\x61\
        \x74\x6f\x6d\xb3\x06\x53\x79\x6d\x62\x6f\x6c\x84\x84\x84\x84\x84\
        \xb3\x06\x42\x75\x6e\x64\x6c\x65\xb4\xb3\x03\x72\x65\x63\xb4\xb3\
        \x03\x6c\x69\x74\xb3\x06\x62\x75\x6e\x64\x6c\x65\x84\xb4\xb3\x05\
        \x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x07\
        \x6d\x6f\x64\x75\x6c\x65\x73\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\
        \x07\x4d\x6f\x64\x75\x6c\x65\x73\x84\x84\x84\x84\x84\xb3\x06\x53\
        \x63\x68\x65\x6d\x61\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\
        \x74\xb3\x06\x73\x63\x68\x65\x6d\x61\x84\xb4\xb3\x05\x74\x75\x70\
        \x6c\x65\xb5\xb4\xb3\x04\x64\x69\x63\x74\xb7\xb3\x07\x76\x65\x72\
        \x73\x69\x6f\x6e\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x07\x76\x65\
        \x72\x73\x69\x6f\x6e\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x07\x56\
        \x65\x72\x73\x69\x6f\x6e\x84\x84\xb3\x0b\x64\x65\x66\x69\x6e\x69\
        \x74\x69\x6f\x6e\x73\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x0b\x64\
        \x65\x66\x69\x6e\x69\x74\x69\x6f\x6e\x73\xb4\xb3\x03\x72\x65\x66\
        \xb5\x84\xb3\x0b\x44\x65\x66\x69\x6e\x69\x74\x69\x6f\x6e\x73\x84\
        \x84\xb3\x0c\x65\x6d\x62\x65\x64\x64\x65\x64\x54\x79\x70\x65\xb4\
        \xb3\x05\x6e\x61\x6d\x65\x64\xb3\x0c\x65\x6d\x62\x65\x64\x64\x65\
        \x64\x54\x79\x70\x65\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x10\x45\
        \x6d\x62\x65\x64\x64\x65\x64\x54\x79\x70\x65\x4e\x61\x6d\x65\x84\
        \x84\x84\x84\x84\x84\x84\xb3\x07\x42\x69\x6e\x64\x69\x6e\x67\xb4\
        \xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\x05\x6e\x61\x6d\
        \x65\x64\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\
        \x61\x6d\x65\x64\xb3\x04\x6e\x61\x6d\x65\xb4\xb3\x04\x61\x74\x6f\
        \x6d\xb3\x06\x53\x79\x6d\x62\x6f\x6c\x84\x84\xb4\xb3\x05\x6e\x61\
        \x6d\x65\x64\xb3\x07\x70\x61\x74\x74\x65\x72\x6e\xb4\xb3\x03\x72\
        \x65\x66\xb5\x84\xb3\x0d\x53\x69\x6d\x70\x6c\x65\x50\x61\x74\x74\
        \x65\x72\x6e\x84\x84\x84\x84\x84\xb3\x07\x4d\x6f\x64\x75\x6c\x65\
        \x73\xb4\xb3\x06\x64\x69\x63\x74\x6f\x66\xb4\xb3\x03\x72\x65\x66\
        \xb5\x84\xb3\x0a\x4d\x6f\x64\x75\x6c\x65\x50\x61\x74\x68\x84\xb4\
        \xb3\x03\x72\x65\x66\xb5\x84\xb3\x06\x53\x63\x68\x65\x6d\x61\x84\
        \x84\xb3\x07\x50\x61\x74\x74\x65\x72\x6e\xb4\xb3\x02\x6f\x72\xb5\
        \xb5\xb1\x0d\x53\x69\x6d\x70\x6c\x65\x50\x61\x74\x74\x65\x72\x6e\
        \xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0d\x53\x69\x6d\x70\x6c\x65\
        \x50\x61\x74\x74\x65\x72\x6e\x84\x84\xb5\xb1\x0f\x43\x6f\x6d\x70\
        \x6f\x75\x6e\x64\x50\x61\x74\x74\x65\x72\x6e\xb4\xb3\x03\x72\x65\
        \x66\xb5\x84\xb3\x0f\x43\x6f\x6d\x70\x6f\x75\x6e\x64\x50\x61\x74\
        \x74\x65\x72\x6e\x84\x84\x84\x84\xb3\x07\x56\x65\x72\x73\x69\x6f\
        \x6e\xb4\xb3\x03\x6c\x69\x74\xb0\x01\x01\x84\xb3\x08\x41\x74\x6f\
        \x6d\x4b\x69\x6e\x64\xb4\xb3\x02\x6f\x72\xb5\xb5\xb1\x07\x42\x6f\
        \x6f\x6c\x65\x61\x6e\xb4\xb3\x03\x6c\x69\x74\xb3\x07\x42\x6f\x6f\
        \x6c\x65\x61\x6e\x84\x84\xb5\xb1\x06\x44\x6f\x75\x62\x6c\x65\xb4\
        \xb3\x03\x6c\x69\x74\xb3\x06\x44\x6f\x75\x62\x6c\x65\x84\x84\xb5\
        \xb1\x0d\x53\x69\x67\x6e\x65\x64\x49\x6e\x74\x65\x67\x65\x72\xb4\
        \xb3\x03\x6c\x69\x74\xb3\x0d\x53\x69\x67\x6e\x65\x64\x49\x6e\x74\
        \x65\x67\x65\x72\x84\x84\xb5\xb1\x06\x53\x74\x72\x69\x6e\x67\xb4\
        \xb3\x03\x6c\x69\x74\xb3\x06\x53\x74\x72\x69\x6e\x67\x84\x84\xb5\
        \xb1\x0a\x42\x79\x74\x65\x53\x74\x72\x69\x6e\x67\xb4\xb3\x03\x6c\
        \x69\x74\xb3\x0a\x42\x79\x74\x65\x53\x74\x72\x69\x6e\x67\x84\x84\
        \xb5\xb1\x06\x53\x79\x6d\x62\x6f\x6c\xb4\xb3\x03\x6c\x69\x74\xb3\
        \x06\x53\x79\x6d\x62\x6f\x6c\x84\x84\x84\x84\xb3\x0a\x44\x65\x66\
        \x69\x6e\x69\x74\x69\x6f\x6e\xb4\xb3\x02\x6f\x72\xb5\xb5\xb1\x02\
        \x6f\x72\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\x02\
        \x6f\x72\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x0b\x74\
        \x75\x70\x6c\x65\x50\x72\x65\x66\x69\x78\xb5\xb4\xb3\x05\x6e\x61\
        \x6d\x65\x64\xb3\x08\x70\x61\x74\x74\x65\x72\x6e\x30\xb4\xb3\x03\
        \x72\x65\x66\xb5\x84\xb3\x10\x4e\x61\x6d\x65\x64\x41\x6c\x74\x65\
        \x72\x6e\x61\x74\x69\x76\x65\x84\x84\xb4\xb3\x05\x6e\x61\x6d\x65\
        \x64\xb3\x08\x70\x61\x74\x74\x65\x72\x6e\x31\xb4\xb3\x03\x72\x65\
        \x66\xb5\x84\xb3\x10\x4e\x61\x6d\x65\x64\x41\x6c\x74\x65\x72\x6e\
        \x61\x74\x69\x76\x65\x84\x84\x84\xb4\xb3\x05\x6e\x61\x6d\x65\x64\
        \xb3\x08\x70\x61\x74\x74\x65\x72\x6e\x4e\xb4\xb3\x05\x73\x65\x71\
        \x6f\x66\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x10\x4e\x61\x6d\x65\
        \x64\x41\x6c\x74\x65\x72\x6e\x61\x74\x69\x76\x65\x84\x84\x84\x84\
        \x84\x84\x84\x84\xb5\xb1\x03\x61\x6e\x64\xb4\xb3\x03\x72\x65\x63\
        \xb4\xb3\x03\x6c\x69\x74\xb3\x03\x61\x6e\x64\x84\xb4\xb3\x05\x74\
        \x75\x70\x6c\x65\xb5\xb4\xb3\x0b\x74\x75\x70\x6c\x65\x50\x72\x65\
        \x66\x69\x78\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x08\x70\x61\
        \x74\x74\x65\x72\x6e\x30\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0c\
        \x4e\x61\x6d\x65\x64\x50\x61\x74\x74\x65\x72\x6e\x84\x84\xb4\xb3\
        \x05\x6e\x61\x6d\x65\x64\xb3\x08\x70\x61\x74\x74\x65\x72\x6e\x31\
        \xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0c\x4e\x61\x6d\x65\x64\x50\
        \x61\x74\x74\x65\x72\x6e\x84\x84\x84\xb4\xb3\x05\x6e\x61\x6d\x65\
        \x64\xb3\x08\x70\x61\x74\x74\x65\x72\x6e\x4e\xb4\xb3\x05\x73\x65\
        \x71\x6f\x66\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0c\x4e\x61\x6d\
        \x65\x64\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\x84\x84\x84\
        \x84\xb5\xb1\x07\x50\x61\x74\x74\x65\x72\x6e\xb4\xb3\x03\x72\x65\
        \x66\xb5\x84\xb3\x07\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\
        \xb3\x0a\x4d\x6f\x64\x75\x6c\x65\x50\x61\x74\x68\xb4\xb3\x05\x73\
        \x65\x71\x6f\x66\xb4\xb3\x04\x61\x74\x6f\x6d\xb3\x06\x53\x79\x6d\
        \x62\x6f\x6c\x84\x84\xb3\x0b\x44\x65\x66\x69\x6e\x69\x74\x69\x6f\
        \x6e\x73\xb4\xb3\x06\x64\x69\x63\x74\x6f\x66\xb4\xb3\x04\x61\x74\
        \x6f\x6d\xb3\x06\x53\x79\x6d\x62\x6f\x6c\x84\xb4\xb3\x03\x72\x65\
        \x66\xb5\x84\xb3\x0a\x44\x65\x66\x69\x6e\x69\x74\x69\x6f\x6e\x84\
        \x84\xb3\x0c\x4e\x61\x6d\x65\x64\x50\x61\x74\x74\x65\x72\x6e\xb4\
        \xb3\x02\x6f\x72\xb5\xb5\xb1\x05\x6e\x61\x6d\x65\x64\xb4\xb3\x03\
        \x72\x65\x66\xb5\x84\xb3\x07\x42\x69\x6e\x64\x69\x6e\x67\x84\x84\
        \xb5\xb1\x09\x61\x6e\x6f\x6e\x79\x6d\x6f\x75\x73\xb4\xb3\x03\x72\
        \x65\x66\xb5\x84\xb3\x07\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\
        \x84\xb3\x0d\x53\x69\x6d\x70\x6c\x65\x50\x61\x74\x74\x65\x72\x6e\
        \xb4\xb3\x02\x6f\x72\xb5\xb5\xb1\x03\x61\x6e\x79\xb4\xb3\x03\x6c\
        \x69\x74\xb3\x03\x61\x6e\x79\x84\x84\xb5\xb1\x04\x61\x74\x6f\x6d\
        \xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\x04\x61\x74\
        \x6f\x6d\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\
        \x61\x6d\x65\x64\xb3\x08\x61\x74\x6f\x6d\x4b\x69\x6e\x64\xb4\xb3\
        \x03\x72\x65\x66\xb5\x84\xb3\x08\x41\x74\x6f\x6d\x4b\x69\x6e\x64\
        \x84\x84\x84\x84\x84\x84\xb5\xb1\x08\x65\x6d\x62\x65\x64\x64\x65\
        \x64\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\x08\x65\
        \x6d\x62\x65\x64\x64\x65\x64\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\
        \xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x09\x69\x6e\x74\x65\x72\
        \x66\x61\x63\x65\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0d\x53\x69\
        \x6d\x70\x6c\x65\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\x84\
        \x84\xb5\xb1\x03\x6c\x69\x74\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\
        \x6c\x69\x74\xb3\x03\x6c\x69\x74\x84\xb4\xb3\x05\x74\x75\x70\x6c\
        \x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x05\x76\x61\x6c\x75\
        \x65\xb3\x03\x61\x6e\x79\x84\x84\x84\x84\x84\xb5\xb1\x05\x73\x65\
        \x71\x6f\x66\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\
        \x05\x73\x65\x71\x6f\x66\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\
        \xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x07\x70\x61\x74\x74\x65\x72\
        \x6e\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0d\x53\x69\x6d\x70\x6c\
        \x65\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\x84\x84\xb5\xb1\
        \x05\x73\x65\x74\x6f\x66\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\
        \x69\x74\xb3\x05\x73\x65\x74\x6f\x66\x84\xb4\xb3\x05\x74\x75\x70\
        \x6c\x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x07\x70\x61\x74\
        \x74\x65\x72\x6e\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0d\x53\x69\
        \x6d\x70\x6c\x65\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\x84\
        \x84\xb5\xb1\x06\x64\x69\x63\x74\x6f\x66\xb4\xb3\x03\x72\x65\x63\
        \xb4\xb3\x03\x6c\x69\x74\xb3\x06\x64\x69\x63\x74\x6f\x66\x84\xb4\
        \xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\
        \xb3\x03\x6b\x65\x79\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0d\x53\
        \x69\x6d\x70\x6c\x65\x50\x61\x74\x74\x65\x72\x6e\x84\x84\xb4\xb3\
        \x05\x6e\x61\x6d\x65\x64\xb3\x05\x76\x61\x6c\x75\x65\xb4\xb3\x03\
        \x72\x65\x66\xb5\x84\xb3\x0d\x53\x69\x6d\x70\x6c\x65\x50\x61\x74\
        \x74\x65\x72\x6e\x84\x84\x84\x84\x84\x84\xb5\xb1\x03\x52\x65\x66\
        \xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x03\x52\x65\x66\x84\x84\x84\
        \x84\xb3\x0f\x43\x6f\x6d\x70\x6f\x75\x6e\x64\x50\x61\x74\x74\x65\
        \x72\x6e\xb4\xb3\x02\x6f\x72\xb5\xb5\xb1\x03\x72\x65\x63\xb4\xb3\
        \x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\xb3\x03\x72\x65\x63\x84\
        \xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\
        \x64\xb3\x05\x6c\x61\x62\x65\x6c\xb4\xb3\x03\x72\x65\x66\xb5\x84\
        \xb3\x0c\x4e\x61\x6d\x65\x64\x50\x61\x74\x74\x65\x72\x6e\x84\x84\
        \xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x06\x66\x69\x65\x6c\x64\x73\
        \xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0c\x4e\x61\x6d\x65\x64\x50\
        \x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\x84\x84\xb5\xb1\x05\x74\
        \x75\x70\x6c\x65\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\
        \xb3\x05\x74\x75\x70\x6c\x65\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\
        \xb5\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x08\x70\x61\x74\x74\x65\
        \x72\x6e\x73\xb4\xb3\x05\x73\x65\x71\x6f\x66\xb4\xb3\x03\x72\x65\
        \x66\xb5\x84\xb3\x0c\x4e\x61\x6d\x65\x64\x50\x61\x74\x74\x65\x72\
        \x6e\x84\x84\x84\x84\x84\x84\x84\xb5\xb1\x0b\x74\x75\x70\x6c\x65\
        \x50\x72\x65\x66\x69\x78\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\
        \x69\x74\xb3\x0b\x74\x75\x70\x6c\x65\x50\x72\x65\x66\x69\x78\x84\
        \xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\xb3\x05\x6e\x61\x6d\x65\
        \x64\xb3\x05\x66\x69\x78\x65\x64\xb4\xb3\x05\x73\x65\x71\x6f\x66\
        \xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x0c\x4e\x61\x6d\x65\x64\x50\
        \x61\x74\x74\x65\x72\x6e\x84\x84\x84\xb4\xb3\x05\x6e\x61\x6d\x65\
        \x64\xb3\x08\x76\x61\x72\x69\x61\x62\x6c\x65\xb4\xb3\x03\x72\x65\
        \x66\xb5\x84\xb3\x12\x4e\x61\x6d\x65\x64\x53\x69\x6d\x70\x6c\x65\
        \x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\x84\x84\xb5\xb1\x04\
        \x64\x69\x63\x74\xb4\xb3\x03\x72\x65\x63\xb4\xb3\x03\x6c\x69\x74\
        \xb3\x04\x64\x69\x63\x74\x84\xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\
        \xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x07\x65\x6e\x74\x72\x69\x65\
        \x73\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x11\x44\x69\x63\x74\x69\
        \x6f\x6e\x61\x72\x79\x45\x6e\x74\x72\x69\x65\x73\x84\x84\x84\x84\
        \x84\x84\x84\x84\xb3\x10\x45\x6d\x62\x65\x64\x64\x65\x64\x54\x79\
        \x70\x65\x4e\x61\x6d\x65\xb4\xb3\x02\x6f\x72\xb5\xb5\xb1\x05\x66\
        \x61\x6c\x73\x65\xb4\xb3\x03\x6c\x69\x74\x80\x84\x84\xb5\xb1\x03\
        \x52\x65\x66\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\x03\x52\x65\x66\
        \x84\x84\x84\x84\xb3\x10\x4e\x61\x6d\x65\x64\x41\x6c\x74\x65\x72\
        \x6e\x61\x74\x69\x76\x65\xb4\xb3\x05\x74\x75\x70\x6c\x65\xb5\xb4\
        \xb3\x05\x6e\x61\x6d\x65\x64\xb3\x0c\x76\x61\x72\x69\x61\x6e\x74\
        \x4c\x61\x62\x65\x6c\xb4\xb3\x04\x61\x74\x6f\x6d\xb3\x06\x53\x74\
        \x72\x69\x6e\x67\x84\x84\xb4\xb3\x05\x6e\x61\x6d\x65\x64\xb3\x07\
        \x70\x61\x74\x74\x65\x72\x6e\xb4\xb3\x03\x72\x65\x66\xb5\x84\xb3\
        \x07\x50\x61\x74\x74\x65\x72\x6e\x84\x84\x84\x84\xb3\x11\x44\x69\
        \x63\x74\x69\x6f\x6e\x61\x72\x79\x45\x6e\x74\x72\x69\x65\x73\xb4\
        \xb3\x06\x64\x69\x63\x74\x6f\x66\xb3\x03\x61\x6e\x79\xb4\xb3\x03\
        \x72\x65\x66\xb5\x84\xb3\x12\x4e\x61\x6d\x65\x64\x53\x69\x6d\x70\
        \x6c\x65\x50\x61\x74\x74\x65\x72\x6e\x84\x84\xb3\x12\x4e\x61\x6d\
        \x65\x64\x53\x69\x6d\x70\x6c\x65\x50\x61\x74\x74\x65\x72\x6e\xb4\
        \xb3\x02\x6f\x72\xb5\xb5\xb1\x05\x6e\x61\x6d\x65\x64\xb4\xb3\x03\
        \x72\x65\x66\xb5\x84\xb3\x07\x42\x69\x6e\x64\x69\x6e\x67\x84\x84\
        \xb5\xb1\x09\x61\x6e\x6f\x6e\x79\x6d\x6f\x75\x73\xb4\xb3\x03\x72\
        \x65\x66\xb5\x84\xb3\x0d\x53\x69\x6d\x70\x6c\x65\x50\x61\x74\x74\
        \x65\x72\x6e\x84\x84\x84\x84\x84\xb3\x0c\x65\x6d\x62\x65\x64\x64\
        \x65\x64\x54\x79\x70\x65\x80\x84\x84\x84\x84"
}
