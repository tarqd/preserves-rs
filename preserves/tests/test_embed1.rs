use std::sync::Arc;

use preserves::*;

#[test] fn test_embed1() -> Result<(), Box<dyn std::error::Error>> {
    let bin: Vec<u8> = vec![134, 134, 176, 0];
    let val = preserves::iovalue_view(Arc::from(bin.clone()), true)?;
    assert_eq!(val, IOValue::embedded(IOValue::embedded(IOValue::new(0))));

    let encoded = PackedWriter::encode_iovalue(&val)?;
    assert_eq!(&read_all_iovalues_packed(&encoded[..], true)?, &[val.clone()]);
    assert_eq!(&read_all_iovalues_packed(&bin[..], true)?, &[val.clone()]);
    assert_eq!(&PackedWriter::encode_iovalue(&val)?, &bin);
    Ok(())
}
