pub mod constants;
pub mod reader;
pub mod view;
pub mod writer;

pub use reader::PackedReader;
pub use view::Packed;
pub use view::View;
pub use writer::PackedWriter;

use crate::Domain;
use crate::DomainDecode;
use crate::IOValue;
use crate::IOValueDomainDecode;
use crate::Value;
use crate::ValueImpl;
use crate::reader::ReaderResult;

/// Views the binary-encoded value in `bs`.
pub fn view<D: Domain, P: Packed + 'static, Dec: DomainDecode<D>>(
    bs: P,
    decode_embedded: Option<&mut Dec>,
    read_annotations: bool,
) -> ReaderResult<Value<D>> {
    Ok(View::new(bs, decode_embedded, read_annotations)?.owned_value())
}

/// Views the binary-encoded [IOValue] in `bs`.
pub fn iovalue_view<P: Packed + 'static>(bs: P, read_annotations: bool) -> ReaderResult<IOValue> {
    Ok(view::<_, _, IOValueDomainDecode>(bs, None, read_annotations)?.into())
}
