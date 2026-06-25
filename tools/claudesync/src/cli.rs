//! Thin command-line shell over the library. Keep logic in the modules.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand, ValueEnum};

use crate::component::{discover, ComponentKind};
use crate::sync::{Mode, StatusReport, SyncSummary};
use crate::validate::{validate_repo, Report, Severity};

#[derive(Parser)]
#[command(
    name = "claudesync",
    version,
    about = "Synchronize and upgrade reusable Claude Code configuration"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate this repo's reusable components.
    Validate {
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
    /// List the reusable components available in this repo.
    List {
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
    /// Install this config into a target codebase's .claude directory.
    Sync {
        /// The target codebase root (its `.claude/` will be created/updated).
        target: PathBuf,
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        #[arg(long, value_enum, default_value_t = ModeArg::Link)]
        mode: ModeArg,
        /// Comma-separated subset: skills,agents,commands (default: all).
        #[arg(long, value_delimiter = ',')]
        components: Vec<String>,
    },
    /// Show drift between a target and this repo.
    Status {
        /// The target codebase root.
        target: PathBuf,
    },
    /// Pull the latest config and re-apply it to a target.
    Update {
        /// The target codebase root.
        target: PathBuf,
        /// Skip `git pull` and just re-apply the current source.
        #[arg(long)]
        no_pull: bool,
    },
}

#[derive(Copy, Clone, ValueEnum)]
enum ModeArg {
    Link,
    Copy,
}

impl From<ModeArg> for Mode {
    fn from(m: ModeArg) -> Mode {
        match m {
            ModeArg::Link => Mode::Link,
            ModeArg::Copy => Mode::Copy,
        }
    }
}

/// Parse arguments, dispatch, and translate the result into a process exit code.
pub fn run() -> ExitCode {
    match Cli::parse().exec() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

impl Cli {
    fn exec(self) -> Result<ExitCode> {
        match self.command {
            Command::Validate { repo } => {
                let report = validate_repo(&repo)?;
                print_validation(&report);
                Ok(exit_code(!report.has_errors()))
            }
            Command::List { repo } => {
                print_list(&repo)?;
                Ok(ExitCode::SUCCESS)
            }
            Command::Sync {
                target,
                repo,
                mode,
                components,
            } => {
                let kinds = resolve_kinds(&components)?;
                let (summary, _) = crate::sync::sync(&repo, &target, mode.into(), &kinds)?;
                print_sync(&summary, &target);
                Ok(ExitCode::SUCCESS)
            }
            Command::Status { target } => {
                let report = crate::sync::status(&target)?;
                print_status(&report);
                Ok(exit_code(report.is_clean()))
            }
            Command::Update { target, no_pull } => {
                let (summary, _) = crate::sync::update(&target, !no_pull)?;
                print_sync(&summary, &target);
                Ok(ExitCode::SUCCESS)
            }
        }
    }
}

fn exit_code(ok: bool) -> ExitCode {
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn resolve_kinds(components: &[String]) -> Result<Vec<ComponentKind>> {
    if components.is_empty() {
        return Ok(ComponentKind::ALL.to_vec());
    }
    let mut kinds = Vec::new();
    for c in components {
        match ComponentKind::parse(c) {
            Some(k) => {
                if !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
            None => bail!("unknown component {c:?} (expected skills, agents, or commands)"),
        }
    }
    Ok(kinds)
}

fn print_validation(report: &Report) {
    for issue in &report.issues {
        let tag = match issue.severity {
            Severity::Error => "error",
            Severity::Warning => "warn",
        };
        println!("{tag}: {}: {}", issue.path, issue.message);
    }
    if report.has_errors() {
        let errors = report
            .issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count();
        println!("✗ {errors} error(s) across {} component(s)", report.checked);
    } else {
        println!("✓ {} component(s) valid", report.checked);
    }
}

fn print_list(repo: &Path) -> Result<()> {
    for kind in ComponentKind::ALL {
        let items = discover(repo, kind)?;
        println!("{} ({})", kind.dir_name(), items.len());
        for item in items {
            println!("  - {}", item.name);
        }
    }
    Ok(())
}

fn print_sync(summary: &SyncSummary, target: &Path) {
    for c in &summary.linked {
        println!("linked  {c}");
    }
    for c in &summary.copied {
        println!("copied  {c}");
    }
    println!("→ installed into {}/.claude", target.display());
}

fn print_status(report: &StatusReport) {
    println!("mode: {}", report.mode);
    let report_group = |label: &str, items: &[String]| {
        for item in items {
            println!("  {label}: {item}");
        }
    };
    report_group("broken-link", &report.link_broken);
    report_group("modified", &report.modified);
    report_group("missing", &report.missing);
    report_group("upgrade-available", &report.outdated);
    if report.is_clean() {
        println!("✓ in sync");
    } else {
        println!("✗ drift detected");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn resolve_kinds_defaults_to_all() {
        assert_eq!(resolve_kinds(&[]).unwrap(), ComponentKind::ALL.to_vec());
    }

    #[test]
    fn resolve_kinds_dedupes_and_parses() {
        let kinds = resolve_kinds(&["agents".into(), "agent".into()]).unwrap();
        assert_eq!(kinds, vec![ComponentKind::Agents]);
    }

    #[test]
    fn resolve_kinds_rejects_unknown() {
        assert!(resolve_kinds(&["nonsense".into()]).is_err());
    }

    #[test]
    fn cli_parses_subcommands() {
        // Smoke test that the clap definition is internally consistent.
        Cli::command().debug_assert();
    }
}
