//! Validate that a repo's reusable components are well-formed.

use std::fs;
use std::path::Path;

use anyhow::Result;

use crate::component::{discover, parse_meta, read_frontmatter, ComponentKind, Frontmatter};

#[derive(Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug)]
pub struct Issue {
    pub severity: Severity,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub issues: Vec<Issue>,
    /// Number of components (and settings.json) inspected.
    pub checked: usize,
}

impl Report {
    pub fn has_errors(&self) -> bool {
        self.issues.iter().any(|i| i.severity == Severity::Error)
    }

    fn error(&mut self, path: &Path, message: impl Into<String>) {
        self.issues.push(Issue {
            severity: Severity::Error,
            path: path.display().to_string(),
            message: message.into(),
        });
    }
}

/// Validate every component under `root`, plus `settings.json` if present.
pub fn validate_repo(root: &Path) -> Result<Report> {
    let mut report = Report::default();

    let settings = root.join("settings.json");
    if settings.exists() {
        report.checked += 1;
        let raw = fs::read_to_string(&settings)?;
        if let Err(e) = serde_json::from_str::<serde_json::Value>(&raw) {
            report.error(&settings, format!("invalid JSON: {e}"));
        }
    }

    for kind in ComponentKind::ALL {
        for item in discover(root, kind)? {
            report.checked += 1;
            validate_item(&mut report, kind, &item.manifest_path);
        }
    }
    Ok(report)
}

fn validate_item(report: &mut Report, kind: ComponentKind, path: &Path) {
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => {
            report.error(path, "expected file is missing or unreadable");
            return;
        }
    };

    match read_frontmatter(&raw) {
        Frontmatter::Absent => {
            if kind.requires_meta() {
                report.error(
                    path,
                    "missing YAML frontmatter (need `name` and `description`)",
                );
            }
        }
        Frontmatter::Unterminated => {
            report.error(path, "frontmatter opened with `---` but was never closed");
        }
        Frontmatter::Present(yaml) => match parse_meta(&yaml) {
            Ok(meta) if kind.requires_meta() => {
                if meta.name.as_deref().unwrap_or("").trim().is_empty() {
                    report.error(path, "frontmatter is missing a non-empty `name`");
                }
                if meta.description.as_deref().unwrap_or("").trim().is_empty() {
                    report.error(path, "frontmatter is missing a non-empty `description`");
                }
            }
            Ok(_) => {}
            Err(e) => report.error(path, format!("invalid frontmatter YAML: {e}")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(root: &Path, rel: &str, contents: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    #[test]
    fn clean_repo_has_no_errors() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "settings.json", "{\"permissions\": {}}");
        write(
            root,
            "skills/good/SKILL.md",
            "---\nname: good\ndescription: d\n---\n",
        );
        write(
            root,
            "agents/rev.md",
            "---\nname: rev\ndescription: d\n---\n",
        );
        write(root, "commands/c.md", "no frontmatter needed here\n");

        let report = validate_repo(root).unwrap();
        assert!(!report.has_errors(), "issues: {:?}", report.issues);
        assert_eq!(report.checked, 4);
    }

    #[test]
    fn flags_skill_missing_description() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "skills/bad/SKILL.md", "---\nname: bad\n---\n");
        let report = validate_repo(root).unwrap();
        assert!(report.has_errors());
        assert!(report
            .issues
            .iter()
            .any(|i| i.message.contains("description")));
    }

    #[test]
    fn flags_invalid_settings_json() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "settings.json", "{ not json ]");
        let report = validate_repo(root).unwrap();
        assert!(report.has_errors());
    }

    #[test]
    fn flags_unterminated_frontmatter() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "agents/x.md", "---\nname: x\nnever closes\n");
        let report = validate_repo(root).unwrap();
        assert!(report.has_errors());
        assert!(report.issues.iter().any(|i| i.message.contains("closed")));
    }
}
