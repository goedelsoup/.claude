//! Discovery and frontmatter parsing for reusable components.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

/// The reusable component kinds that live as directories in the repo root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentKind {
    Skills,
    Agents,
    Commands,
}

impl ComponentKind {
    /// All kinds, in install order.
    pub const ALL: [ComponentKind; 3] = [
        ComponentKind::Skills,
        ComponentKind::Agents,
        ComponentKind::Commands,
    ];

    /// The directory name this kind occupies in the repo and in a target's
    /// `.claude/` directory.
    pub fn dir_name(self) -> &'static str {
        match self {
            ComponentKind::Skills => "skills",
            ComponentKind::Agents => "agents",
            ComponentKind::Commands => "commands",
        }
    }

    /// Whether this kind's files require `name`/`description` frontmatter.
    pub fn requires_meta(self) -> bool {
        matches!(self, ComponentKind::Skills | ComponentKind::Agents)
    }

    /// Parse a kind from a user-supplied string (singular or plural).
    pub fn parse(s: &str) -> Option<ComponentKind> {
        match s.trim().to_ascii_lowercase().as_str() {
            "skill" | "skills" => Some(ComponentKind::Skills),
            "agent" | "agents" => Some(ComponentKind::Agents),
            "command" | "commands" => Some(ComponentKind::Commands),
            _ => None,
        }
    }
}

/// The YAML frontmatter fields this tool cares about. Unknown fields (e.g.
/// `tools:`, `argument-hint:`) are ignored.
#[derive(Debug, Deserialize)]
pub struct Meta {
    pub name: Option<String>,
    pub description: Option<String>,
}

/// The result of attempting to read YAML frontmatter from markdown content.
#[derive(Debug, PartialEq, Eq)]
pub enum Frontmatter {
    /// No leading `---` delimiter.
    Absent,
    /// An opening `---` with no matching closing delimiter.
    Unterminated,
    /// The raw YAML found between the delimiters.
    Present(String),
}

/// Extract YAML frontmatter from markdown content.
pub fn read_frontmatter(content: &str) -> Frontmatter {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut lines = content.lines();
    match lines.next() {
        Some(line) if line.trim_end() == "---" => {}
        _ => return Frontmatter::Absent,
    }
    let mut yaml = String::new();
    for line in lines {
        if line.trim_end() == "---" {
            return Frontmatter::Present(yaml);
        }
        yaml.push_str(line);
        yaml.push('\n');
    }
    Frontmatter::Unterminated
}

/// Parse the meaningful fields out of a frontmatter YAML block.
pub fn parse_meta(yaml: &str) -> Result<Meta> {
    serde_yaml::from_str(yaml).context("frontmatter is not valid YAML")
}

/// A discovered component instance.
#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    /// The component's name (skill dir name, or agent/command file stem).
    pub name: String,
    /// The file carrying frontmatter (`SKILL.md` for skills, the file itself
    /// for agents and commands).
    pub manifest_path: PathBuf,
}

/// Discover all instances of `kind` under `root`. Returns an empty vec when the
/// component directory does not exist.
pub fn discover(root: &Path, kind: ComponentKind) -> Result<Vec<Item>> {
    let dir = root.join(kind.dir_name());
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut items = Vec::new();
    let entries = fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        match kind {
            ComponentKind::Skills => {
                if entry.file_type()?.is_dir() {
                    items.push(Item {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        manifest_path: path.join("SKILL.md"),
                    });
                }
            }
            ComponentKind::Agents | ComponentKind::Commands => {
                if path.extension().and_then(|e| e.to_str()) == Some("md") {
                    let name = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    items.push(Item {
                        name,
                        manifest_path: path,
                    });
                }
            }
        }
    }
    items.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_well_formed_frontmatter() {
        let md = "---\nname: foo\ndescription: bar\n---\n\n# Body\n";
        match read_frontmatter(md) {
            Frontmatter::Present(yaml) => {
                let meta = parse_meta(&yaml).unwrap();
                assert_eq!(meta.name.as_deref(), Some("foo"));
                assert_eq!(meta.description.as_deref(), Some("bar"));
            }
            other => panic!("expected Present, got {other:?}"),
        }
    }

    #[test]
    fn reports_absent_when_no_delimiter() {
        assert_eq!(read_frontmatter("# Just a heading\n"), Frontmatter::Absent);
    }

    #[test]
    fn reports_unterminated_when_closing_missing() {
        assert_eq!(
            read_frontmatter("---\nname: foo\nno closing here\n"),
            Frontmatter::Unterminated
        );
    }

    #[test]
    fn tolerates_a_leading_bom() {
        let md = "\u{feff}---\nname: foo\n---\n";
        assert!(matches!(read_frontmatter(md), Frontmatter::Present(_)));
    }

    #[test]
    fn ignores_unknown_frontmatter_fields() {
        let yaml = "name: r\ndescription: d\ntools: Read, Bash\nargument-hint: x\n";
        let meta = parse_meta(yaml).unwrap();
        assert_eq!(meta.name.as_deref(), Some("r"));
    }

    #[test]
    fn parse_kind_accepts_singular_and_plural() {
        assert_eq!(ComponentKind::parse("skills"), Some(ComponentKind::Skills));
        assert_eq!(ComponentKind::parse("Agent"), Some(ComponentKind::Agents));
        assert_eq!(ComponentKind::parse("nope"), None);
    }

    #[test]
    fn discover_finds_skills_agents_and_commands() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("skills/alpha")).unwrap();
        fs::write(
            root.join("skills/alpha/SKILL.md"),
            "---\nname: alpha\n---\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("agents")).unwrap();
        fs::write(root.join("agents/beta.md"), "---\nname: beta\n---\n").unwrap();
        fs::write(root.join("agents/notes.txt"), "ignored").unwrap();

        let skills = discover(root, ComponentKind::Skills).unwrap();
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].name, "alpha");
        assert!(skills[0].manifest_path.ends_with("SKILL.md"));

        let agents = discover(root, ComponentKind::Agents).unwrap();
        assert_eq!(agents.len(), 1, "non-md files are ignored");
        assert_eq!(agents[0].name, "beta");

        // Missing directory is not an error.
        assert!(discover(root, ComponentKind::Commands).unwrap().is_empty());
    }
}
