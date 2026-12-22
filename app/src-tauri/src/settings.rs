//! What is remembered between starts. No passwords, no sound, no history.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// The computer with Claude Code, as in `ssh <host>`.
    pub host: Option<String>,
    /// Connect when the program starts.
    pub enabled: bool,
    /// Microphone name; the system's choice if absent.
    pub mic: Option<String>,
    pub always_on: bool,
    /// `ru`, `en` or `kk`.
    pub language: Option<String>,
}

pub struct Store {
    file: PathBuf,
    now: Mutex<Settings>,
}

impl Store {
    pub fn open(file: PathBuf) -> Self {
        let text = std::fs::read(&file).unwrap_or_default();
        let now = Mutex::new(serde_json::from_slice(&text).unwrap_or_default());
        Self { file, now }
    }

    pub fn get(&self) -> Settings {
        self.now.lock().unwrap().clone()
    }

    pub fn edit(&self, change: impl FnOnce(&mut Settings)) -> Settings {
        let mut now = self.now.lock().unwrap();
        change(&mut now);
        // Losing the settings is annoying, but no reason to stop working.
        let new = self.file.with_extension("new");
        let saved = self
            .file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&new, serde_json::to_vec_pretty(&*now)?))
            .and_then(|()| std::fs::rename(&new, &self.file));
        if let Err(e) = saved {
            eprintln!("cannot save the settings: {e}");
        }
        now.clone()
    }
}
