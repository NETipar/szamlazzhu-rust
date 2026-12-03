//! Hands every Markdown guide under `docs/` to rustdoc, so the examples in them compile and run
//! as doctests.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=docs");

    let mut guides = Vec::new();
    collect(Path::new("docs"), &mut guides)?;
    guides.sort();

    let mut modules = String::new();

    for (index, guide) in guides.iter().enumerate() {
        let path = fs::canonicalize(guide)?;
        let path = path.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "guide paths must be UTF-8")
        })?;

        // `{path:?}` writes a Rust string literal, which escapes Windows path separators.
        writeln!(
            modules,
            "#[doc = include_str!({path:?})]\nmod guide_{index} {{}}"
        )
        .expect("writing to a String cannot fail");
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));

    fs::write(out_dir.join("guides.rs"), modules)
}

/// Collects the `.md` files under `directory`. A missing directory holds no guides.
fn collect(directory: &Path, guides: &mut Vec<PathBuf>) -> io::Result<()> {
    if !directory.is_dir() {
        return Ok(());
    }

    for entry in fs::read_dir(directory)? {
        let path = entry?.path();

        if path.is_dir() {
            collect(&path, guides)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            guides.push(path);
        }
    }

    Ok(())
}
