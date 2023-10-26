# Preserves core: value representation, codecs, and Serde support

This crate implements [Preserves](https://preserves.dev/) for Rust, including

 - serde support (modules [de], [ser], [symbol], [set])

 - plain Preserves value support, plus [text][crate::value::text] and
   [binary][crate::value::packed] codecs (the [value] module)
