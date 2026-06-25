//! The install manifest written into a target's `.claude/` directory.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// File name of the manifest within a target's `.claude/` directory.
pub const MANIFEST_NAME: &str = ".claudesync-manifest.json";

/// Record of what `claudesync` installed into a target and how.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    /// Absolute path of the source repo the config came from.
    pub source: PathBuf,
    /// `"link"` or `"copy"`.
    pub mode: String,
    /// Relative path under `.claude/` -> SHA-256 hex (copy mode only).
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

impl Manifest {
    /// The manifest path inside a target's `.claude/` directory.
    pub fn path_in(claude_dir: &Path) -> PathBuf {
        claude_dir.join(MANIFEST_NAME)
    }

    pub fn load(path: &Path) -> Result<Manifest> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("reading manifest {}", path.display()))?;
        serde_json::from_str(&raw).with_context(|| format!("parsing manifest {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(path, raw + "\n")
            .with_context(|| format!("writing manifest {}", path.display()))?;
        Ok(())
    }
}

/// SHA-256 of a file's contents, as lower-case hex.
pub fn hash_file(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("hashing {}", path.display()))?;
    Ok(hash_bytes(&bytes))
}

/// SHA-256 of a byte slice, as lower-case hex.
pub fn hash_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut acc, b| {
            let _ = write!(acc, "{b:02x}");
            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_stable_and_distinct() {
        assert_eq!(hash_bytes(b"hello"), hash_bytes(b"hello"));
        assert_ne!(hash_bytes(b"hello"), hash_bytes(b"world"));
        // Known SHA-256 of "hello".
        assert_eq!(
            hash_bytes(b"hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn manifest_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = Manifest::path_in(dir.path());
        let mut files = BTreeMap::new();
        files.insert("skills/a/SKILL.md".to_string(), hash_bytes(b"x"));
        let manifest = Manifest {
            source: PathBuf::from("/repo"),
            mode: "copy".to_string(),
            files,
        };
        manifest.save(&path).unwrap();
        let loaded = Manifest::load(&path).unwrap();
        assert_eq!(manifest, loaded);
    }
}
