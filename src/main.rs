use anyhow::Result;
use argh::FromArgs;

#[derive(FromArgs)]
/// Reach new heights.
struct Args {
    /// files to work on
    #[argh(option, short = 'm', arg_name = "manifest", long = "manifest")]
    manifests: Vec<String>,
    /// crates to drop path dependencies from
    #[argh(option, short = 'c', arg_name = "crate", long = "crate")]
    crates: Vec<String>,
}

fn main() -> Result<()> {
    let args: Args = argh::from_env();

    let crate_refs: Vec<&str> = args.crates.iter().map(|s| s.as_str()).collect();

    let filter = if crate_refs.is_empty() {
        None
    } else {
        Some(crate_refs.as_slice())
    };

    let manifests = if args.manifests.is_empty() {
        vec!["Cargo.toml".to_string()]
    } else {
        args.manifests
    };

    for file in &manifests {
        drop_path_deps::drop_path_deps(file, filter)?;
    }

    Ok(())
}
