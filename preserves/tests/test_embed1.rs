use std::sync::Arc;

use preserves::*;

#[derive(Debug, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
struct Short {
    n: u16,
}

impl Domain for Short {}

struct ShortCodec {
    seen: Vec<IOValue>,
}

impl DomainDecode<Short> for ShortCodec {
    fn decode_value(&mut self, v: IOValue) -> ReaderResult<Short> {
        match SyntaxError::from_range_check(v.to_i32()).map_err(|e| e.at(None))? {
            n if n >= 0 && n < 65536 => {
                self.seen.push(v);
                Ok(Short { n: n as u16 })
            }
            n => Err(SyntaxError::NumberOutOfRange(n.into()).at(None)),
        }
    }
}

impl DomainEncode<Short> for ShortCodec {
    fn encode_value(&mut self, d: &Short) -> std::io::Result<IOValue> {
        Ok(IOValue::new(d.n))
    }
}

#[test] fn test_embed1() {
    let bin: Vec<u8> = vec![134, 134, 176, 0];
    let val = iovalue_view(Arc::from(bin.clone()), true).unwrap();
    assert_eq!(val, IOValue::embedded(IOValue::embedded(IOValue::new(0))));

    let encoded = PackedWriter::encode_iovalue(&val).unwrap();
    assert_eq!(&read_all_iovalues_packed(&encoded[..], true).unwrap(), &[val.clone()]);
    assert_eq!(&read_all_iovalues_packed(&bin[..], true).unwrap(), &[val.clone()]);
    assert_eq!(&PackedWriter::encode_iovalue(&val).unwrap(), &bin);
}

#[test] fn test_embed_short1() {
    let bin: &'static [u8] = b"\xb4\xb3\x01a\x86\xb0\x01\x7f\x84";
    let val = iovalue_view(bin, true).unwrap();
    assert_eq!(val, "<a #:127>".parse().unwrap());
    assert_eq!(val.index(0).as_embedded().unwrap().owned_value(), Value::new(127));
    let mut codec = ShortCodec { seen: Vec::new() };
    let r = view(bin, &mut codec, true);
    assert_eq!(r.unwrap(), Value::record(Value::symbol("a"), vec![Value::embedded(Short { n: 127 })]));
    assert_eq!(codec.seen, vec![IOValue::new(127)]);
}
