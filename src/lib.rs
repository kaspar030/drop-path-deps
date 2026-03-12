use std::io::Write;

use anyhow::Result;
use toml_edit::DocumentMut;

/// Drop path dependencies from a Cargo manifest file.
///
/// - `path` — path to the `Cargo.toml` manifest
/// - `crates` — if `None`, drop **all** path deps; if `Some(&["foo", "bar"])`,
///   only drop path deps for those crates
///
/// Returns `Ok(true)` if the file was modified, `Ok(false)` otherwise.
pub fn drop_path_deps(path: &str, crates: Option<&[&str]>) -> Result<bool> {
    let toml = std::fs::read_to_string(path)?;
    if !toml.contains("dependencies") {
        println!("{path}: doesn't contain \"dependencies\"");
        return Ok(false);
    }

    let mut doc = toml.parse::<DocumentMut>().expect("invalid doc");
    let mut changed = false;

    if let Some(deps) = doc.get_mut("dependencies") {
        let deps = deps.as_table_like_mut().unwrap();

        match crates {
            None => {
                // Drop all path dependencies
                for (crate_, dep) in deps.iter_mut() {
                    if let Some(dep) = dep.as_table_like_mut() {
                        if dep.contains_key("path") {
                            println!(
                                "{path}: {crate_}: removing path \"{}\"",
                                dep.get("path").unwrap().as_str().unwrap()
                            );
                            dep.remove("path");
                            changed = true;
                        }
                    }
                }
            }
            Some(filter) => {
                // Drop path dependencies only for the specified crates
                for crate_ in filter {
                    if let Some(dep) = deps.get_mut(crate_) {
                        if let Some(dep) = dep.as_table_like_mut() {
                            if dep.contains_key("path") {
                                println!(
                                    "{path}: {crate_}: removing path \"{}\"",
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
    }

    if changed {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(path)?;
        file.write_all(doc.to_string().as_bytes())?;
    }

    Ok(changed)
}
