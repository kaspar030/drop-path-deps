# drop-path-deps

Remove `path` keys from dependencies in Cargo manifest files, so that only the registry (crates.io) version is used.

## CLI Usage

```sh
# Drop all path dependencies from ./Cargo.toml (default)
drop-path-deps

# Drop all path dependencies from specific manifests
drop-path-deps -m subcrate/Cargo.toml -m other/Cargo.toml

# Drop path dependencies only for specific crates
drop-path-deps -c foo -c bar
```

### Options

| Flag | Description |
|------|-------------|
| `-m`, `--manifest` | Path to a `Cargo.toml` file (repeatable, defaults to `Cargo.toml`) |
| `-c`, `--crate` | Crate name to drop the path dependency from (repeatable) |

## Library Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
drop-path-deps = "0.1"
```

Then call `drop_path_deps`:

```rust
use drop_path_deps::drop_path_deps;

// Drop all path dependencies
let changed = drop_path_deps("path/to/Cargo.toml", None)?;

// Drop path dependencies only for specific crates
let changed = drop_path_deps("path/to/Cargo.toml", Some(&["foo", "bar"]))?;
```

The function returns `Ok(true)` if the file was modified, `Ok(false)` otherwise.
