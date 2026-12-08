//! Exercise cleanup through the CLI against a disposable bare Git remote.
#![cfg(unix)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "Integration fixtures run isolated subprocesses and assert their outputs"
)]

use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

use serde_json::{Value, json};

// Hooks export repository-local Git variables. Git documents these names via
// rev-parse so fixtures can detach from both ordinary and linked worktrees.
fn isolated_command(program: &str) -> Command {
    static LOCAL_ENV: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let variables = LOCAL_ENV.get_or_init(|| {
        let output = Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    });
    let mut cmd = Command::new(program);
    for var in variables {
        cmd.env_remove(var);
    }
    cmd.env_remove("GIT_TEMPLATE_DIR")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null");
    cmd
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = isolated_command("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn seed_repo(root: &Path) -> std::path::PathBuf {
    git(root, &["init", "-b", "main", "repo"]);
    git(root, &["init", "--bare", "remote.git"]);
    let repo = root.join("repo");
    git(&repo, &["config", "user.name", "Test"]);
    git(&repo, &["config", "user.email", "test@example.invalid"]);
    git(
        &repo,
        &[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-m",
            "base",
        ],
    );
    git(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            root.join("remote.git").to_str().unwrap(),
        ],
    );
    git(&repo, &["worktree", "add", "-b", "topic", "../linked"]);
    git(&repo, &["push", "origin", "topic"]);
    repo
}

#[test]
fn cleanup_preserves_dirty_worktree_and_reused_remote_then_removes_matching_refs() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let repo = seed_repo(root);
    let sha = git(&repo, &["rev-parse", "topic"]);
    let stub = root.join("gh");
    fs::write(
        &stub,
        "#!/bin/sh\ncase \"$1\" in\n --version) echo 'gh version 2.97.0';;\n auth) exit 0;;\n pr) \
         cat \"$RGF_TEST_PR\";;\n *) exit 1;;\nesac\n",
    )
    .unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let fixture = root.join("pr.json");
    let run = |cross: bool, oid: &str, success: bool| {
        let pr = json!({"number":1,"title":"Fixture","state":"MERGED","isDraft":false,
            "author":{"login":"tester","id":"1"},"baseRefName":"main","headRefName":"topic",
            "isCrossRepository":cross,"headRefOid":oid,"mergedAt":"2026-01-01T00:00:00Z","url":"test"});
        fs::write(&fixture, pr.to_string()).unwrap();
        let output = isolated_command(env!("CARGO_BIN_EXE_rgf"))
            .current_dir(&repo)
            .env("PATH", &path)
            .env("RGF_TEST_PR", &fixture)
            .args([
                "--platform",
                "github",
                "pr",
                "cleanup",
                "1",
                "--worktree",
                "../linked",
                "--output",
                "json",
            ])
            .output()
            .unwrap();
        assert_eq!(
            output.status.success(),
            success,
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["success"], success);
        value["data"][0].clone()
    };

    let dirty = root.join("linked/untracked.txt");
    fs::write(&dirty, "preserve").unwrap();
    assert!(run(false, &sha, false)["error"].is_string());
    assert_eq!(fs::read_to_string(&dirty).unwrap(), "preserve");
    fs::remove_file(dirty).unwrap();
    assert!(run(true, &sha, false)["error"].is_string());
    git(
        &repo,
        &[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-m",
            "later",
        ],
    );
    git(&repo, &["push", "origin", "HEAD:refs/heads/topic"]);
    assert!(run(false, &sha, false)["error"].is_string());
    assert!(root.join("linked").exists());
    assert_eq!(git(&repo, &["rev-parse", "topic"]), sha);
    git(&repo, &["push", "--force", "origin", "topic"]);
    let remote = root.join("remote.git");
    git(&remote, &["config", "receive.denyDeletes", "true"]);
    let partial = run(false, &sha, false);
    assert_eq!(partial["worktreeRemoved"], true);
    assert_eq!(partial["localDeleted"], true);
    assert_eq!(partial["remoteDeleted"], false);
    git(&remote, &["config", "receive.denyDeletes", "false"]);
    let retried = run(false, &sha, true);
    assert_eq!(retried["remoteDeleted"], true);
    assert!(!root.join("linked").exists());
    assert_eq!(git(&repo, &["branch", "--list", "topic"]), "");
    assert_eq!(git(&repo, &["ls-remote", "origin", "refs/heads/topic"]), "");
}
