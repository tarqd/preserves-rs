use preserves_schema::compiler::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let buildroot = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());

    let mut gen_dir = buildroot.clone();
    gen_dir.push("src/test_schema/schemas");

    let mut c = CompilerConfig::new("crate::test_schema::schemas".to_owned());

    let inputs = expand_inputs(&vec!["test-schema.prb".to_owned()])?;
    c.load_schemas_and_bundles(&inputs, &vec![])?;
    Ok(compile(&c, &mut CodeCollector::files(gen_dir))?)
}
