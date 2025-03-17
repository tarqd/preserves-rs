use preserves_schema::compiler::*;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let buildroot = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());

    let mut gen_dir = buildroot.clone();
    gen_dir.push("src/schemas");

    let mut c = CompilerConfig::new("crate::schemas".to_owned());

    let inputs = expand_inputs(&vec!["path.bin".to_owned()])?;
    c.load_schemas_and_bundles(&inputs, &vec![])?;

    Ok(compile(&c, &mut CodeCollector::files(gen_dir))?)
}
