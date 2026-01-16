use std::io::Write;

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

    /// drop *all* path dependencies
    #[argh(switch)]
    all: bool,
}

fn main() -> Result<()> {
    use toml_edit::DocumentMut;

    let args: Args = argh::from_env();

    for file in args.manifests {
        let mut changed = false;
        let toml = std::fs::read_to_string(&file)?;
        if !toml.contains("dependencies") {
            println!("{file}: doesn't contain \"dependencies\"");
            continue;
        }
        let mut doc = toml.parse::<DocumentMut>().expect("invalid doc");

        if let Some(deps) = doc.get_mut("dependencies") {
            if args.all {
                let deps = deps.as_table_like_mut().unwrap();
                for (crate_, dep) in deps.iter_mut() {
                    if let Some(dep) = dep.as_table_like_mut() {
                        if dep.contains_key("path") {
                            println!(
                                "{file}: {crate_}: removing path \"{}\"",
                                dep.get("path").unwrap().as_str().unwrap()
                            );
                            dep.remove("path");
                            changed = true;
                        }
                    }
                }
            } else {
                for crate_ in &args.crates {
                    if let Some(dep) = deps.get_mut(crate_) {
                        if let Some(dep) = dep.as_table_like_mut() {
                            if dep.contains_key("path") {
                                println!(
                                    "{file}: {crate_}: removing path \"{}\"",
                                    dep.get("path").unwrap().as_str().unwrap()
                                );
                                dep.remove("path");
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        if changed {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(file)?;

            file.write_all(doc.to_string().as_bytes())?;
        }
    }

    Ok(())
}
