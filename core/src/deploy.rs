//! Installing, updating and removing the agent on the server.

use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[allow(clippy::match_single_binding)] // generated; empty without agents
mod embedded {
    include!(concat!(env!("OUT_DIR"), "/agents.rs"));
}

/// Overrides the embedded agents; used by tests and development builds.
pub const AGENT_DIR_VAR: &str = "MICFERRY_AGENT_DIR";

const ARCHES: [&str; 2] = ["x86_64", "aarch64"];

/// Agent binaries for all supported architectures.
pub struct Agents {
    binaries: Vec<(&'static str, Vec<u8>)>,
    build_id: String,
}

impl Agents {
    pub fn load() -> Result<Self, String> {
        let dir = std::env::var_os(AGENT_DIR_VAR).map(PathBuf::from);
        let mut binaries = Vec::new();
        for arch in ARCHES {
            let bytes = match &dir {
                Some(dir) => std::fs::read(dir.join(format!("micferry-agent-{arch}"))).ok(),
                None => embedded::agent(arch).map(<[u8]>::to_vec),
            };
            if let Some(bytes) = bytes {
                binaries.push((arch, bytes));
            }
        }
        if binaries.is_empty() {
            return Err("this build does not contain the Linux agent".into());
        }
        Ok(Self::new(binaries))
    }

    #[cfg(all(test, unix))]
    pub(crate) fn fake() -> Self {
        Self::new(vec![("x86_64", Vec::new()), ("aarch64", Vec::new())])
    }

    fn new(binaries: Vec<(&'static str, Vec<u8>)>) -> Self {
        let mut hash = Sha256::new();
        for (arch, bytes) in &binaries {
            hash.update(arch);
            hash.update(bytes);
        }
        let build_id = hash
            .finalize()
            .iter()
            .take(8)
            .map(|b| format!("{b:02x}"))
            .collect();
        Self { binaries, build_id }
    }

    pub fn get(&self, arch: &str) -> Option<&[u8]> {
        // `uname -m` says arm64 on some systems.
        let arch = if arch == "arm64" { "aarch64" } else { arch };
        let found = self.binaries.iter().find(|(a, _)| *a == arch);
        found.map(|(_, b)| b.as_slice())
    }

    /// Starts the agent, or reports that this exact build is not installed.
    pub fn serve_script(&self) -> String {
        format!(
            "d=\"$HOME/.local/share/micferry/bin\"; \
             if [ \"$(cat \"$d/build-id\" 2>/dev/null)\" = {} ] && [ -x \"$d/micferry-agent\" ]; \
             then exec \"$d/micferry-agent\" serve; \
             else echo \"MICFERRY need-agent $(uname -m)\"; fi",
            self.build_id
        )
    }

    /// Installs the agent from stdin. The move is atomic, so a running copy
    /// is not disturbed and an interrupted upload changes nothing.
    pub fn install_script(&self) -> String {
        format!(
            "set -e; umask 077; d=\"$HOME/.local/share/micferry/bin\"; mkdir -p \"$d\"; \
             cd \"$d\"; trap \"rm -f new.$$\" EXIT; cat > new.$$; chmod 700 new.$$; \
             ./new.$$ setup; mv -f new.$$ micferry-agent; echo {} > build-id",
            self.build_id
        )
    }
}

/// Removes everything Micferry added to the server.
pub const REMOVE_SCRIPT: &str = "a=\"$HOME/.local/share/micferry/bin/micferry-agent\"; \
     if [ -x \"$a\" ]; then \"$a\" remove; else echo \"Micferry is not installed here\"; fi";

/// Package names for a shell. They come from the server, so anything that is
/// not a plain package name is refused.
pub(crate) fn plain_packages(packages: &[String]) -> Option<String> {
    let plain = |p: &String| {
        p.starts_with(|c: char| c.is_ascii_alphanumeric())
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    };
    (!packages.is_empty() && packages.iter().all(plain)).then(|| packages.join(" "))
}

/// The command that installs missing packages, for people to read or run.
///
/// `--no-remove`: on a Linux desktop PulseAudio could push out PipeWire.
pub fn install_command(packages: &[String]) -> Option<String> {
    let packages = plain_packages(packages)?;
    Some(format!(
        "sudo apt-get update && sudo apt-get install --no-remove {packages}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_package_names_reach_a_shell() {
        let list = |p: &[&str]| p.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let good = install_command(&list(&["pulseaudio", "libasound2-plugins"])).unwrap();
        assert!(good.ends_with("--no-remove pulseaudio libasound2-plugins"));
        for bad in ["", "a;b", "$(x)", "-y", "a b", "\"x"] {
            assert_eq!(install_command(&list(&[bad])), None, "{bad}");
        }
        assert_eq!(install_command(&[]), None);
    }

    #[test]
    fn build_id_depends_on_content_and_arch_is_found() {
        let a = Agents::new(vec![("x86_64", vec![1]), ("aarch64", vec![2])]);
        let b = Agents::new(vec![("x86_64", vec![1]), ("aarch64", vec![3])]);
        assert_ne!(a.build_id, b.build_id);
        assert_eq!(a.get("x86_64"), Some(&[1u8][..]));
        assert_eq!(a.get("arm64"), Some(&[2u8][..]));
        assert_eq!(a.get("riscv64"), None);
        assert!(a.serve_script().contains(&a.build_id));
    }

    #[test]
    fn scripts_survive_single_quoting() {
        let a = Agents::new(vec![("x86_64", vec![1])]);
        for s in [&a.serve_script(), &a.install_script(), REMOVE_SCRIPT] {
            assert!(!s.contains(['\'', '\\']), "{s}");
        }
    }
}
