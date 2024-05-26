pub mod constants;
pub mod reader;
pub mod view;
pub mod writer;

pub use reader::PackedReader;
pub use view::View;
pub use writer::PackedWriter;

use crate::Domain;
use crate::DomainDecode;
use crate::IOValue;
use crate::IOValueDomainDecode;
use crate::Value;
use crate::ValueImpl;

use std::io;
use std::sync::Arc;

/// Views the binary-encoded value in the given byte vector `bs`.
pub fn view<D: Domain, Dec: DomainDecode<D>>(
    bs: &[u8],
    decode_embedded: Option<&mut Dec>,
) -> io::Result<Value<D>> {
    Ok(View::new(Arc::new(bs.to_vec()), decode_embedded)?.owned_value())
}

/// Views the binary-encoded [IOValue] in the given byte vector `bs`.
pub fn iovalue_view(bs: &[u8]) -> io::Result<IOValue> {
    Ok(view::<_, IOValueDomainDecode>(bs, None)?.into())
}
