//! Read-only `GitCode` acceptance against existing PR, release and Actions fixtures.

#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "Fixture expectations fail the test with local context"
)]

use e2e_core::{TestConfig, TtyMode, TtyRunner, scratch_repo_dir};
use serde_json::Value;

async fn read(runner: &TtyRunner, args: &[&str]) -> Value {
    let mut command = args.to_vec();
    command.extend(["--platform", "gitcode", "--output", "json"]);
    let output = runner.run(&command).await.expect("run rgf");
    assert!(output.status.success(), "{args:?}: {}", output.stderr);
    let response: Value = serde_json::from_str(&output.stdout).expect("JSON output");
    assert_eq!(response["success"], true);
    response["data"].clone()
}

fn runner(config: &TestConfig, dir: &std::path::Path) -> TtyRunner {
    let mut runner = TtyRunner::new(TtyMode::NonInteractive);
    runner.dir(dir.to_path_buf());
    for (key, value) in config.gitcode_env() {
        runner.env(key, value);
    }
    runner
}

fn fixture(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

#[tokio::test]
async fn test_should_read_pr_changes_and_release_assets() {
    let config = TestConfig::from_env_lenient();
    let Some(repo) = config.gitcode_test_repo.as_deref() else {
        return;
    };

    let scratch = scratch_repo_dir(&format!("https://gitcode.com/{repo}.git"))
        .await
        .expect("scratch repo");
    let runner = runner(&config, scratch.path());
    let number = fixture("E2E_GITCODE_SMOKE_PR", "4");
    let tag = fixture("E2E_GITCODE_SMOKE_RELEASE", "v0.1.0-test-issue368");

    let diff = read(&runner, &["pr", "diff", &number]).await;
    assert!(diff["diff"].as_str().is_some_and(|diff| !diff.is_empty()));
    let patch = read(&runner, &["pr", "patch", &number]).await;
    assert!(
        patch["patch"]
            .as_str()
            .is_some_and(|patch| patch.starts_with("From "))
    );

    let release = read(&runner, &["release", "view", &tag]).await;
    assert_eq!(release["tagName"], tag);
    assert!(
        release["assets"]
            .as_array()
            .is_some_and(|assets| !assets.is_empty())
    );
}

async fn successful_actions_run(runner: &TtyRunner, branch: &str) -> String {
    let runs = read(runner, &["pipeline", "status", "--branch", branch]).await;
    runs.as_array()
        .expect("run list")
        .iter()
        .filter(|run| run["status"] == "success")
        .find_map(|run| run["id"].as_str())
        .expect("successful Actions run with native ID")
        .to_owned()
}

#[tokio::test]
async fn test_should_read_actions_jobs_by_native_id() {
    let config = TestConfig::from_env_lenient();
    let Some(repo) = config.gitcode_test_repo.as_deref() else {
        return;
    };
    let branch = fixture("E2E_GITCODE_ACTIONS_BRANCH", "main");

    let scratch = scratch_repo_dir(&format!("https://gitcode.com/{repo}.git"))
        .await
        .expect("scratch repo");
    let runner = runner(&config, scratch.path());
    let id = successful_actions_run(&runner, &branch).await;

    let jobs = read(&runner, &["pipeline", "jobs", "--pipeline-id", &id]).await;
    assert!(jobs.as_array().is_some_and(|jobs| !jobs.is_empty()));
}

#[tokio::test]
#[ignore = "requires a runner that can download GitCode log archives"]
async fn test_should_download_actions_logs_by_native_id() {
    let config = TestConfig::from_env_lenient();
    let Some(repo) = config.gitcode_test_repo.as_deref() else {
        return;
    };
    let branch = fixture("E2E_GITCODE_ACTIONS_BRANCH", "main");

    let scratch = scratch_repo_dir(&format!("https://gitcode.com/{repo}.git"))
        .await
        .expect("scratch repo");
    let runner = runner(&config, scratch.path());
    let id = successful_actions_run(&runner, &branch).await;

    let logs = read(&runner, &["pipeline", "logs", "--pipeline-id", &id]).await;
    assert_eq!(logs["pipeline_id"], id);
    assert!(
        logs["logs"]
            .as_str()
            .is_some_and(|logs| !logs.trim().is_empty())
    );
}
