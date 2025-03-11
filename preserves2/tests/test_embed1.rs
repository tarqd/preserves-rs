use std::{io, sync::Arc};

use preserves2::{BinarySource, BytesBinarySource, IOValue, IOValueDomainDecode, IOValues, PackedWriter, View};

fn decode_all(bytes: &'_ [u8]) -> io::Result<Vec<IOValue>> {
    IOValues::new(BytesBinarySource::new(bytes).into_packed()).collect()
}

#[test] fn test_embed1() -> io::Result<()> {
    let bin: Vec<u8> = vec![134, 134, 176, 0];
    let val = IOValue::new(View::new(Arc::from(bin.clone()), Some(&mut IOValueDomainDecode))?);
    assert_eq!(
        val,
        IOValue::new(preserves2::shell::Embedded::new(
            IOValue::new(preserves2::shell::Embedded::new(
                IOValue::new(0))))));

    let encoded = PackedWriter::encode(&val)?;
    assert_eq!(&decode_all(&encoded[..])?, &[val.clone()]);
    assert_eq!(&decode_all(&bin[..])?, &[val.clone()]);
    assert_eq!(&PackedWriter::encode(&val)?, &bin);
    Ok(())
}
