//! Computers the user already connects to, read from the SSH configuration.
//! The configuration is never changed.

use std::fs;
use std::path::{Path, PathBuf};

/// Names from `Host` lines of `~/.ssh/config`, in the order of the file.
pub fn known(home: &Path) -> Vec<String> {
    let ssh = home.join(".ssh");
    let mut found = Vec::new();
    read(&ssh.join("config"), &ssh, home, 0, &mut found);
    found
}

fn read(file: &Path, ssh: &Path, home: &Path, depth: u8, found: &mut Vec<String>) {
    // The same limit as in OpenSSH.
    if depth > 16 {
        return;
    }
    let Ok(text) = fs::read(file) else { return };
    for line in String::from_utf8_lossy(&text).lines() {
        let line = line.trim();
        let end = line.find(|c: char| c.is_whitespace() || c == '=');
        let Some((key, rest)) = end.map(|i| line.split_at(i)) else {
            continue;
        };
        let rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '=');
        let values = words(rest);
        if key.eq_ignore_ascii_case("host") {
            for name in values {
                if is_computer(&name) && !found.contains(&name) {
                    found.push(name);
                }
            }
        } else if key.eq_ignore_ascii_case("include") {
            for pattern in values {
                for path in expand(&pattern, ssh, home) {
                    read(&path, ssh, home, depth + 1, found);
                }
            }
        }
    }
}

/// Splits at spaces, respecting double quotes; stops at a comment.
fn words(text: &str) -> Vec<String> {
    let (mut all, mut word, mut quoted) = (Vec::new(), String::new(), false);
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted && word.is_empty() => break,
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    all.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        all.push(word);
    }
    all
}

/// Not a pattern, and not a service that only stores code.
fn is_computer(name: &str) -> bool {
    let lower = name.to_lowercase();
    !name.contains(['*', '?', '!'])
        && !name.starts_with('-')
        && !["github", "gitlab", "bitbucket"]
            .iter()
            .any(|s| lower.contains(s))
}

/// Resolves an `Include`; `*` and `?` work in the file name.
fn expand(pattern: &str, ssh: &Path, home: &Path) -> Vec<PathBuf> {
    let path = match pattern.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => ssh.join(pattern),
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if !name.contains(['*', '?']) {
        return vec![path];
    }
    let entries = path.parent().and_then(|dir| fs::read_dir(dir).ok());
    let mut files: Vec<_> = entries
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            !file.starts_with('.') && matches(name.as_bytes(), file.as_bytes())
        })
        .map(|e| e.path())
        .collect();
    files.sort();
    files
}

fn matches(pattern: &[u8], name: &[u8]) -> bool {
    match (pattern.first(), name.first()) {
        (None, None) => true,
        (Some(b'*'), _) => {
            matches(&pattern[1..], name) || (!name.is_empty() && matches(pattern, &name[1..]))
        }
        (Some(b'?'), Some(_)) => matches(&pattern[1..], &name[1..]),
        (Some(p), Some(n)) if p == n => matches(&pattern[1..], &name[1..]),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_computers_and_skips_patterns_and_code_hosting() {
        let home = std::env::temp_dir().join(format!("mf-hosts-{}", std::process::id()));
        fs::create_dir_all(home.join(".ssh/conf.d")).unwrap();
        fs::write(
            home.join(".ssh/config"),
            "# mine\nInclude conf.d/*.conf\nHost first second # note\n  HostName 192.0.2.1\n\
             host=\"third\"\nHost *\n  User me\nHost !no web-? github.com\nHost first\n\
             Include ~/.ssh/config\nInclude missing\n",
        )
        .unwrap();
        fs::write(home.join(".ssh/conf.d/a.conf"), "Host included\n").unwrap();
        fs::write(home.join(".ssh/conf.d/b.txt"), "Host not-included\n").unwrap();
        assert_eq!(known(&home), ["included", "first", "second", "third"]);
        fs::remove_dir_all(&home).unwrap();
        assert!(known(&home).is_empty());
    }
}
