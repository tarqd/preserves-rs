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
    let bin: &'static [u8] = b"\x86\xb0\x01\x7f";
    let val = iovalue_view(bin, true).unwrap();
    assert_eq!(val, "#:127".parse().unwrap());
    assert_eq!(val.as_embedded().unwrap().owned_value(), Value::new(127));
    let mut codec = ShortCodec { seen: Vec::new() };
    let r = view(bin, &mut codec, true).unwrap();
    assert_eq!(r, Value::embedded(Short { n: 127 }));
    assert_eq!(codec.seen, vec![IOValue::new(127)]);
}

#[test] fn test_embed_short2() {
    let bin: &'static [u8] = b"\xb4\xb3\x01a\x86\xb0\x01\x7f\x84";
    let val = iovalue_view(bin, true).unwrap();
    assert_eq!(val, "<a #:127>".parse().unwrap());
    assert_eq!(val.index(0).as_embedded().unwrap().owned_value(), Value::new(127));
    let mut codec = ShortCodec { seen: Vec::new() };
    let r = view(bin, &mut codec, true);
    assert_eq!(r.unwrap(), Value::record(Value::symbol("a"), vec![Value::embedded(Short { n: 127 })]));
    assert_eq!(codec.seen, vec![IOValue::new(127)]);
}

#[test] fn test_embed_short3() {
    let bin: &'static [u8] = b"\xb4\xb3\x01a\x86\xb0\x02\x7f\xff\x86\xb0\x02\x7f\xfe\x84";
    let val = iovalue_view(bin, true).unwrap();
    assert_eq!(val, "<a #:32767 #:32766>".parse().unwrap());
    assert_eq!(val.iter().map(|item| item.as_embedded().unwrap().owned_value()).collect::<Vec<_>>(),
               vec![Value::new(32767), Value::new(32766)]);
    let mut codec = ShortCodec { seen: Vec::new() };
    let r = view(bin, &mut codec, true).unwrap();
    assert_eq!(r, Value::record(Value::symbol("a"), vec![
        Value::embedded(Short { n: 32767 }),
        Value::embedded(Short { n: 32766 }),
    ]));
    assert_eq!(codec.seen, vec![IOValue::new(32767), IOValue::new(32766)]);
}

#[test] fn test_embed_short4() {
    use std::convert::TryFrom;
    let bin: &'static [u8] = b"\xb4\xb3\x01a\x86\xb0\x02\x7f\xff\x86\xb0\x01\xff\x84";
    let val = iovalue_view(bin, true).unwrap();
    assert_eq!(val, "<a #:32767 #:-1>".parse().unwrap());
    assert_eq!(val.iter().map(|item| item.as_embedded().unwrap().owned_value()).collect::<Vec<_>>(),
               vec![Value::new(32767), Value::new(-1)]);
    let mut codec = ShortCodec { seen: Vec::new() };
    assert!(matches!(view(bin, &mut codec, true), Err(Error::SyntaxError {
        detail: SyntaxError::NumberOutOfRange(i), .. }) if i32::try_from(&i) == Ok(-1)));
    assert_eq!(codec.seen, vec![IOValue::new(32767)]);
}

#[test] fn test_embed_short_foreach() {
    let bin: &'static [u8] = b"\xb4\xb3\x01a\x86\xb0\x02\x7f\xff\x86\xb0\x02\x7f\xfe\x84";
    let mut codec = ShortCodec { seen: Vec::new() };
    let r = view(bin, &mut codec, true).unwrap();
    let mut numbers = vec![];
    r.foreach_embedded(&mut |s| Ok(numbers.push(s.n))).unwrap();
    assert_eq!(numbers, vec![32767, 32766]);
}
