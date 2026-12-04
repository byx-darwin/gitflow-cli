//! Read-only `GitCode` issue pagination checks against a configured fixture.
//!
//! A scoped CI credential uses its existing test repository, which must have
//! at least two issues. To exercise a full upstream page, set
//! `E2E_GITCODE_PAGINATION_REPO` to an accessible repository with over 100 issues.
//! Local runs without a configured test repository use the public fixture.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "Test code uses unwrap/expect/indexing for simplicity"
)]

use e2e_core::{TestConfig, TtyMode, TtyRunner, scratch_repo_dir};

/// 默认样本仓库：公开、只读、issue 数 >200。
const DEFAULT_PAGINATION_REPO: &str = "openharmony/docs";

#[tokio::test]
async fn test_should_report_gitcode_issue_list_truncation() {
    let config = TestConfig::from_env_lenient();
    let large_fixture = std::env::var("E2E_GITCODE_PAGINATION_REPO")
        .ok()
        .filter(|repo| !repo.is_empty());
    let (repo, limit) = match (
        large_fixture.as_deref(),
        config.gitcode_test_repo.as_deref(),
    ) {
        (Some(repo), _) => (repo, "150"),
        (None, Some(repo)) => (repo, "1"),
        (None, None) => (DEFAULT_PAGINATION_REPO, "150"),
    };

    if large_fixture.is_none() && config.gitcode_test_repo.is_none() {
        let mut probe = TtyRunner::new(TtyMode::NonInteractive);
        for (key, value) in config.gitcode_env() {
            probe.env(key, value);
        }
        let output = probe
            .run(&[
                "auth",
                "status",
                "--platform",
                "gitcode",
                "--output",
                "json",
            ])
            .await
            .unwrap();
        if !output.status.success() {
            eprintln!("skipped: gitcode CLI not available or not authenticated");
            return;
        }
    }

    let scratch = scratch_repo_dir(&format!("https://gitcode.com/{repo}.git"))
        .await
        .expect("scratch repo setup must succeed");

    let mut runner = TtyRunner::new(TtyMode::NonInteractive);
    runner.dir(scratch.path().to_path_buf());
    for (key, value) in config.gitcode_env() {
        runner.env(key, value);
    }

    let output = runner
        .run(&[
            "issue",
            "list",
            "--platform",
            "gitcode",
            "--state",
            "all",
            "--limit",
            limit,
            "--output",
            "json",
        ])
        .await
        .unwrap();

    assert!(output.status.success(), "stderr: {}", output.stderr);
    let parsed: serde_json::Value =
        serde_json::from_str(&output.stdout).expect("stdout must be a JSON envelope");
    assert_eq!(parsed["success"], serde_json::json!(true));

    let items = parsed["data"]
        .as_array()
        .expect("data must be an array of issues");
    let truncated = parsed["pagination"]["truncated"]
        .as_bool()
        .expect("envelope must carry pagination.truncated");

    if limit == "1" {
        assert_eq!(items.len(), 1);
        assert!(
            truncated,
            "repository {repo} must contain at least two issues"
        );
    } else {
        assert!(
            items.len() > 100 || truncated,
            "returned {} issues with truncated={truncated}; repository {repo} must contain over \
             100 issues",
            items.len()
        );
    }
}
