//! Embeds the Linux agent when `MICFERRY_AGENT_DIR` points to its binaries.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-env-changed=MICFERRY_AGENT_DIR");
    let dir = env::var_os("MICFERRY_AGENT_DIR").map(PathBuf::from);
    let mut arms = String::new();
    for arch in ["x86_64", "aarch64"] {
        let Some(path) = dir
            .as_ref()
            .map(|d| d.join(format!("micferry-agent-{arch}")))
        else {
            continue;
        };
        println!("cargo::rerun-if-changed={}", path.display());
        if let Ok(path) = path.canonicalize() {
            writeln!(arms, "        {arch:?} => Some(include_bytes!({path:?})),").unwrap();
        }
    }
    let code = format!(
        "pub fn agent(arch: &str) -> Option<&'static [u8]> {{\n    match arch {{\n{arms}        _ => None,\n    }}\n}}\n"
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("agents.rs");
    fs::write(out, code).unwrap();
}
