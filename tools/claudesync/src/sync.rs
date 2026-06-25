//! Install (`sync`), inspect (`status`), and upgrade (`update`) a target.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};
use walkdir::WalkDir;

use crate::component::ComponentKind;
use crate::manifest::{hash_bytes, hash_file, Manifest};

/// How the config is installed into a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Symlink `target/.claude/<kind>` back to the repo. Instant upgrades.
    Link,
    /// Copy files into the target and track them with a manifest.
    Copy,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Link => "link",
            Mode::Copy => "copy",
        }
    }
}

/// What a `sync`/`update` did, for reporting.
#[derive(Debug, Default)]
pub struct SyncSummary {
    pub linked: Vec<String>,
    pub copied: Vec<String>,
}

/// Install the given component kinds from `repo` into `target/.claude`.
pub fn sync(
    repo: &Path,
    target: &Path,
    mode: Mode,
    kinds: &[ComponentKind],
) -> Result<(SyncSummary, Manifest)> {
    let repo = repo
        .canonicalize()
        .with_context(|| format!("resolving repo {}", repo.display()))?;
    let claude_dir = target.join(".claude");
    fs::create_dir_all(&claude_dir)
        .with_context(|| format!("creating {}", claude_dir.display()))?;

    let mut summary = SyncSummary::default();
    let mut files = BTreeMap::new();

    for &kind in kinds {
        let src = repo.join(kind.dir_name());
        if !src.exists() {
            continue;
        }
        let dst = claude_dir.join(kind.dir_name());
        match mode {
            Mode::Link => {
                link_component(&src, &dst)?;
                summary.linked.push(kind.dir_name().to_string());
            }
            Mode::Copy => {
                let n = copy_component(&src, &dst, kind, &mut files)?;
                summary
                    .copied
                    .push(format!("{} ({n} files)", kind.dir_name()));
            }
        }
    }

    let manifest = Manifest {
        source: repo,
        mode: mode.as_str().to_string(),
        files,
    };
    manifest.save(&Manifest::path_in(&claude_dir))?;
    Ok((summary, manifest))
}

#[cfg(unix)]
fn make_symlink(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(src, dst)
}

#[cfg(windows)]
fn make_symlink(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(src, dst)
}

fn link_component(src: &Path, dst: &Path) -> Result<()> {
    if let Ok(meta) = fs::symlink_metadata(dst) {
        if meta.file_type().is_symlink() {
            fs::remove_file(dst).with_context(|| format!("replacing symlink {}", dst.display()))?;
        } else {
            bail!(
                "{} already exists and is not a symlink; refusing to overwrite",
                dst.display()
            );
        }
    }
    make_symlink(src, dst)
        .with_context(|| format!("linking {} -> {}", dst.display(), src.display()))?;
    Ok(())
}

fn copy_component(
    src: &Path,
    dst: &Path,
    kind: ComponentKind,
    files: &mut BTreeMap<String, String>,
) -> Result<usize> {
    // Replace any prior install so deletions in the source propagate.
    if let Ok(meta) = fs::symlink_metadata(dst) {
        if meta.file_type().is_symlink() {
            fs::remove_file(dst)?;
        } else {
            fs::remove_dir_all(dst)?;
        }
    }

    let mut count = 0;
    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry.path().strip_prefix(src).unwrap();
        let out = dst.join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let bytes = fs::read(entry.path())?;
        fs::write(&out, &bytes).with_context(|| format!("writing {}", out.display()))?;
        let key = format!(
            "{}/{}",
            kind.dir_name(),
            rel.to_string_lossy().replace('\\', "/")
        );
        files.insert(key, hash_bytes(&bytes));
        count += 1;
    }
    Ok(count)
}

/// Drift between a target and its source repo, derived from the manifest.
#[derive(Debug, Default)]
pub struct StatusReport {
    pub mode: String,
    /// Copy mode: files changed in the target since install.
    pub modified: Vec<String>,
    /// Copy mode: files in the manifest that are gone from the target.
    pub missing: Vec<String>,
    /// Copy mode: files whose source now differs (upgrade available).
    pub outdated: Vec<String>,
    /// Link mode: components whose symlink resolves.
    pub link_ok: Vec<String>,
    /// Link mode: components whose symlink is dangling.
    pub link_broken: Vec<String>,
}

impl StatusReport {
    pub fn is_clean(&self) -> bool {
        self.modified.is_empty()
            && self.missing.is_empty()
            && self.outdated.is_empty()
            && self.link_broken.is_empty()
    }
}

/// Inspect a target installed by `sync` for drift.
pub fn status(target: &Path) -> Result<StatusReport> {
    let claude_dir = target.join(".claude");
    let manifest_path = Manifest::path_in(&claude_dir);
    if !manifest_path.exists() {
        bail!(
            "no claudesync manifest at {} (was this target installed by claudesync?)",
            manifest_path.display()
        );
    }
    let manifest = Manifest::load(&manifest_path)?;
    let mut report = StatusReport {
        mode: manifest.mode.clone(),
        ..Default::default()
    };

    if manifest.mode == "link" {
        for kind in ComponentKind::ALL {
            let link = claude_dir.join(kind.dir_name());
            if let Ok(meta) = fs::symlink_metadata(&link) {
                if meta.file_type().is_symlink() {
                    if link.exists() {
                        report.link_ok.push(kind.dir_name().to_string());
                    } else {
                        report.link_broken.push(kind.dir_name().to_string());
                    }
                }
            }
        }
        return Ok(report);
    }

    for (rel, expected) in &manifest.files {
        match hash_file(&claude_dir.join(rel)) {
            Ok(actual) if &actual != expected => report.modified.push(rel.clone()),
            Ok(_) => {}
            Err(_) => report.missing.push(rel.clone()),
        }
        if let Ok(src_hash) = hash_file(&manifest.source.join(rel)) {
            if &src_hash != expected {
                report.outdated.push(rel.clone());
            }
        }
    }
    Ok(report)
}

/// Pull the latest config (optionally) and re-apply it to a target, preserving
/// the install mode recorded in the manifest.
pub fn update(target: &Path, pull: bool) -> Result<(SyncSummary, Manifest)> {
    let claude_dir = target.join(".claude");
    let manifest = Manifest::load(&Manifest::path_in(&claude_dir))?;
    let mode = match manifest.mode.as_str() {
        "link" => Mode::Link,
        "copy" => Mode::Copy,
        other => bail!("manifest has unknown mode {other:?}"),
    };
    if pull {
        git_pull(&manifest.source)?;
    }
    sync(&manifest.source, target, mode, &ComponentKind::ALL)
}

fn git_pull(repo: &Path) -> Result<()> {
    let status = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["pull", "--ff-only"])
        .status()
        .context("running git pull")?;
    if !status.success() {
        bail!("git pull failed in {}", repo.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Build a minimal source repo and return its temp dir.
    fn source_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("skills/alpha")).unwrap();
        fs::write(
            root.join("skills/alpha/SKILL.md"),
            "---\nname: alpha\ndescription: d\n---\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("agents")).unwrap();
        fs::write(
            root.join("agents/rev.md"),
            "---\nname: rev\ndescription: d\n---\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn copy_install_records_manifest_and_files() {
        let repo = source_repo();
        let target = tempfile::tempdir().unwrap();
        let (summary, manifest) =
            sync(repo.path(), target.path(), Mode::Copy, &ComponentKind::ALL).unwrap();

        assert_eq!(manifest.mode, "copy");
        assert!(manifest.files.contains_key("skills/alpha/SKILL.md"));
        assert!(manifest.files.contains_key("agents/rev.md"));
        assert!(!summary.copied.is_empty());

        let installed = target.path().join(".claude/skills/alpha/SKILL.md");
        assert!(installed.exists());

        // A freshly installed copy reports clean.
        let report = status(target.path()).unwrap();
        assert!(report.is_clean(), "report: {report:?}");
    }

    #[test]
    fn status_detects_local_modification() {
        let repo = source_repo();
        let target = tempfile::tempdir().unwrap();
        sync(repo.path(), target.path(), Mode::Copy, &ComponentKind::ALL).unwrap();

        let installed = target.path().join(".claude/agents/rev.md");
        fs::write(&installed, "tampered\n").unwrap();

        let report = status(target.path()).unwrap();
        assert!(!report.is_clean());
        assert!(report.modified.iter().any(|m| m.contains("rev.md")));
    }

    #[test]
    fn status_detects_available_upgrade() {
        let repo = source_repo();
        let target = tempfile::tempdir().unwrap();
        sync(repo.path(), target.path(), Mode::Copy, &ComponentKind::ALL).unwrap();

        // Change the source after install.
        fs::write(
            repo.path().join("agents/rev.md"),
            "---\nname: rev\ndescription: changed\n---\n",
        )
        .unwrap();

        let report = status(target.path()).unwrap();
        assert!(report.outdated.iter().any(|m| m.contains("rev.md")));
    }

    #[test]
    #[cfg(unix)]
    fn link_install_creates_symlinks() {
        let repo = source_repo();
        let target = tempfile::tempdir().unwrap();
        let (summary, manifest) =
            sync(repo.path(), target.path(), Mode::Link, &ComponentKind::ALL).unwrap();

        assert_eq!(manifest.mode, "link");
        assert!(manifest.files.is_empty());
        assert!(summary.linked.contains(&"skills".to_string()));

        let link = target.path().join(".claude/skills");
        let meta = fs::symlink_metadata(&link).unwrap();
        assert!(meta.file_type().is_symlink());
        assert!(link.join("alpha/SKILL.md").exists());

        let report = status(target.path()).unwrap();
        assert!(report.link_ok.contains(&"skills".to_string()));
        assert!(report.is_clean());
    }

    #[test]
    #[cfg(unix)]
    fn link_refuses_to_clobber_a_real_directory() {
        let repo = source_repo();
        let target = tempfile::tempdir().unwrap();
        // Pre-create a real skills directory in the target.
        fs::create_dir_all(target.path().join(".claude/skills")).unwrap();

        let err = sync(repo.path(), target.path(), Mode::Link, &ComponentKind::ALL).unwrap_err();
        assert!(err.to_string().contains("refusing to overwrite"));
    }

    #[test]
    fn sync_can_select_a_subset_of_components() {
        let repo = source_repo();
        let target = tempfile::tempdir().unwrap();
        let (_, manifest) = sync(
            repo.path(),
            target.path(),
            Mode::Copy,
            &[ComponentKind::Agents],
        )
        .unwrap();
        assert!(manifest.files.keys().all(|k| k.starts_with("agents/")));
        assert!(!target.path().join(".claude/skills").exists());
    }
}
