use anyhow::{Context, Result, bail};
use tiny_wasm_runtime::{
    binary::types::ExportDesc,
    execution::{runtime::Runtime, store::FuncInst},
};

fn main() -> Result<()> {
    let mut args = std::env::args_os();
    let program = args.next().unwrap_or_default();
    let Some(path) = args.next() else {
        bail!(
            "usage: {} <file.wasm>",
            std::path::Path::new(&program).display()
        );
    };
    if args.next().is_some() {
        bail!(
            "usage: {} <file.wasm>",
            std::path::Path::new(&program).display()
        );
    }

    let wasm = std::fs::read(&path)
        .with_context(|| format!("failed to read {}", std::path::Path::new(&path).display()))?;
    let mut runtime = Runtime::instantiate(wasm).context("failed to instantiate module")?;
    let export = runtime
        .store
        .module
        .exports
        .get("_start")
        .context("module must export a zero-argument function named _start")?;
    let ExportDesc::Func(index) = export.desc;
    let Some(FuncInst::Internal(func)) = runtime.store.funcs.get(index as usize) else {
        bail!("_start refers to a missing function");
    };
    if !func.func_type.params.is_empty() || !func.func_type.results.is_empty() {
        bail!("_start must have no parameters or results");
    }
    runtime
        .call("_start", vec![])
        .context("failed to execute _start")?;
    Ok(())
}
