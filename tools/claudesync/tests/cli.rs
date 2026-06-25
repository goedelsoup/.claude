//! End-to-end tests that drive the compiled `claudesync` binary.

use std::fs;
use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

/// Write a minimal but valid source repo into `root`.
fn write_source_repo(root: &Path) {
    let skill = root.join("skills/conventional-commits");
    fs::create_dir_all(&skill).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: conventional-commits\ndescription: write good commits\n---\n# body\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("agents")).unwrap();
    fs::write(
        root.join("agents/code-reviewer.md"),
        "---\nname: code-reviewer\ndescription: review diffs\n---\n# body\n",
    )
    .unwrap();

    fs::write(root.join("settings.json"), "{\"permissions\": {}}").unwrap();
}

fn claudesync() -> Command {
    Command::cargo_bin("claudesync").unwrap()
}

#[test]
fn validate_succeeds_on_a_clean_repo() {
    let repo = tempfile::tempdir().unwrap();
    write_source_repo(repo.path());

    claudesync()
        .args(["validate", "--repo"])
        .arg(repo.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("valid"));
}

#[test]
fn validate_fails_on_a_broken_skill() {
    let repo = tempfile::tempdir().unwrap();
    write_source_repo(repo.path());
    // Remove the required frontmatter.
    fs::write(
        repo.path().join("skills/conventional-commits/SKILL.md"),
        "no frontmatter at all\n",
    )
    .unwrap();

    claudesync()
        .args(["validate", "--repo"])
        .arg(repo.path())
        .assert()
        .failure()
        .stdout(predicate::str::contains("error"));
}

#[test]
fn list_shows_components() {
    let repo = tempfile::tempdir().unwrap();
    write_source_repo(repo.path());

    claudesync()
        .args(["list", "--repo"])
        .arg(repo.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("conventional-commits"))
        .stdout(predicate::str::contains("code-reviewer"));
}

#[test]
fn sync_copy_then_status_reports_clean() {
    let repo = tempfile::tempdir().unwrap();
    write_source_repo(repo.path());
    let target = tempfile::tempdir().unwrap();

    claudesync()
        .args(["sync"])
        .arg(target.path())
        .args(["--repo"])
        .arg(repo.path())
        .args(["--mode", "copy"])
        .assert()
        .success();

    assert!(target
        .path()
        .join(".claude/skills/conventional-commits/SKILL.md")
        .exists());

    claudesync()
        .args(["status"])
        .arg(target.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("in sync"));
}

#[test]
fn status_without_manifest_errors() {
    let target = tempfile::tempdir().unwrap();
    claudesync()
        .args(["status"])
        .arg(target.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("manifest"));
}
