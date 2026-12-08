//! Read GitCode Actions runs, jobs and logs through the official GitCode CLI.

use std::io::{Cursor, Read};

use async_trait::async_trait;
use gitflow_core::{
    CoreError, Result, Session,
    pipeline::{
        JobData, PipelineId, PipelineProvider, PipelineReport, PipelineStatus, PipelineStatusEnum,
    },
};
use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use zip::ZipArchive;

use crate::{
    error::parse_gitcode_error,
    runner::{CommandRunner, RealCommandRunner},
};

/// Provider for GitCode Actions pipelines.
#[derive(Debug, Clone)]
pub struct GitCodePipelineProvider<R: CommandRunner = RealCommandRunner> {
    repo: String,
    runner: R,
}

impl GitCodePipelineProvider {
    /// Create a provider for a GitCode repository given as `owner/repo`.
    #[must_use]
    pub fn new(repo: impl Into<String>) -> Self {
        Self {
            repo: repo.into(),
            runner: RealCommandRunner,
        }
    }

    /// Create a provider for the repository in an existing session.
    #[must_use]
    pub fn with_session(session: &Session) -> Self {
        Self::new(&session.repo)
    }
}

#[derive(Deserialize)]
struct ActionsRun {
    workflow_run_id: String,
    head_branch: String,
    status: String,
    start_time: Option<i64>,
    end_time: Option<i64>,
}

fn actions_time(value: Option<i64>) -> Option<Timestamp> {
    value
        .filter(|&ms| ms > 0)
        .and_then(|ms| Timestamp::from_millisecond(ms).ok())
}

fn actions_status(value: &str) -> (PipelineStatusEnum, Option<&'static str>) {
    match value {
        "COMPLETED" | "SUCCESS" => (PipelineStatusEnum::Success, Some("success")),
        "FAILED" => (PipelineStatusEnum::Failed, Some("failure")),
        "CANCELED" | "CANCELLED" => (PipelineStatusEnum::Cancelled, Some("cancelled")),
        "RUNNING" => (PipelineStatusEnum::Running, None),
        _ => (PipelineStatusEnum::Pending, None),
    }
}

impl From<ActionsRun> for PipelineStatus {
    fn from(run: ActionsRun) -> Self {
        let (status, conclusion) = actions_status(&run.status);
        Self {
            id: PipelineId::Text(run.workflow_run_id),
            ref_name: run.head_branch,
            status,
            conclusion: conclusion.map(str::to_owned),
            created_at: actions_time(run.start_time),
            updated_at: actions_time(run.end_time),
            url: String::new(),
        }
    }
}

#[derive(Deserialize)]
struct ActionsJob {
    id: String,
    name: String,
    status: String,
    start_time: Option<i64>,
    end_time: Option<i64>,
}

impl From<ActionsJob> for JobData {
    fn from(job: ActionsJob) -> Self {
        let (_, conclusion) = actions_status(&job.status);
        Self {
            id: PipelineId::Text(job.id),
            name: job.name,
            status: job.status,
            conclusion: conclusion.map(str::to_owned),
            started_at: actions_time(job.start_time),
            completed_at: actions_time(job.end_time),
            url: String::new(),
        }
    }
}

const MAX_LOG_BYTES: u64 = 16 * 1024 * 1024;

fn append_job_logs(mut budget: u64, archive: Vec<u8>, logs: &mut String) -> Result<u64> {
    let zip_error = |error| CoreError::Platform(format!("Invalid GitCode job log ZIP: {error}"));
    let mut zip = ZipArchive::new(Cursor::new(archive)).map_err(zip_error)?;

    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(zip_error)?;
        if !entry.is_file() {
            continue;
        }
        logs.push_str(&entry.name().map_err(zip_error)?);
        logs.push('\n');

        let mut bytes = Vec::new();
        entry
            .take(budget + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| CoreError::Platform(format!("Failed to read GitCode job log: {e}")))?;
        budget = budget.checked_sub(bytes.len() as u64).ok_or_else(|| {
            CoreError::Platform(format!(
                "GitCode pipeline logs exceed {MAX_LOG_BYTES} bytes"
            ))
        })?;
        logs.push_str(&String::from_utf8_lossy(&bytes));
        if !logs.ends_with('\n') {
            logs.push('\n');
        }
    }

    Ok(budget)
}

impl<R: CommandRunner> GitCodePipelineProvider<R> {
    async fn run_actions(&self, args: &[&str]) -> Result<Vec<u8>> {
        let output = self
            .runner
            .run(&crate::gitcode_binary(), args)
            .await
            .map_err(|e| {
                CoreError::Platform(format!("Failed to run GitCode Actions command: {e}"))
            })?;
        if !output.status.success() {
            return Err(parse_gitcode_error(&output.stderr).into());
        }
        Ok(output.stdout)
    }

    async fn runs(&self, branch: &str, options: &[&str]) -> Result<Vec<ActionsRun>> {
        let mut args = vec![
            "actions", "run", "list", "-R", &self.repo, "--branch", branch, "--json",
        ];
        args.extend_from_slice(options);
        let stdout = self.run_actions(&args).await?;
        serde_json::from_slice(&stdout).map_err(CoreError::Serialization)
    }
}

#[async_trait]
impl<R: CommandRunner + 'static> PipelineProvider for GitCodePipelineProvider<R> {
    async fn status(&self, branch: &str) -> Result<Vec<PipelineStatus>> {
        let runs = self.runs(branch, &["--limit", "30"]).await?;
        Ok(runs.into_iter().map(PipelineStatus::from).collect())
    }

    async fn logs(&self, pipeline_id: &PipelineId) -> Result<String> {
        let run_id = pipeline_id.to_string();
        let mut logs = String::new();
        let mut budget = MAX_LOG_BYTES;
        let jobs = self.jobs(pipeline_id).await?;
        for job in jobs
            .into_iter()
            .filter(|job| job.started_at.is_some() && actions_status(&job.status).0.is_terminal())
        {
            let job_id = job.id.to_string();
            let archive = self
                .run_actions(&["actions", "job", "log", &run_id, &job_id, "-R", &self.repo])
                .await?;
            logs.push_str(&job.name);
            logs.push('\n');
            budget = append_job_logs(budget, archive, &mut logs)?;
        }
        Ok(logs)
    }

    async fn jobs(&self, pipeline_id: &PipelineId) -> Result<Vec<JobData>> {
        let run_id = pipeline_id.to_string();
        let stdout = self
            .run_actions(&[
                "actions", "job", "list", &run_id, "-R", &self.repo, "--json",
            ])
            .await?;
        let jobs: Vec<ActionsJob> =
            serde_json::from_slice(&stdout).map_err(CoreError::Serialization)?;
        Ok(jobs.into_iter().map(JobData::from).collect())
    }

    async fn report(&self, branch: &str, days: u32) -> Result<PipelineReport> {
        let runs = self
            .runs(branch, &["--paginate", "--per-page", "100"])
            .await?;
        let cutoff = Timestamp::now()
            .checked_sub(SignedDuration::from_secs(i64::from(days) * 86_400))
            .unwrap_or(Timestamp::MIN);
        Ok(summarize(
            runs.into_iter().map(PipelineStatus::from),
            cutoff,
        ))
    }
}

fn summarize(runs: impl Iterator<Item = PipelineStatus>, cutoff: Timestamp) -> PipelineReport {
    let mut total_runs = 0;
    let mut successes = 0.0;
    let mut measured = 0.0;
    let mut duration = 0.0;

    for run in runs.filter(|run| run.status.is_terminal()) {
        let (Some(started), finished) = (run.created_at, run.updated_at) else {
            continue;
        };
        if started < cutoff {
            continue;
        }

        total_runs += 1;
        if run.status == PipelineStatusEnum::Success {
            successes += 1.0;
        }
        if let Some(finished) = finished.filter(|finished| *finished >= started) {
            measured += 1.0;
            duration += finished.duration_since(started).as_secs_f64();
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "Run count is bounded by repository history"
    )]
    let success_rate = successes / (total_runs.max(1) as f64);
    PipelineReport {
        total_runs,
        success_rate,
        avg_duration_secs: duration / f64::max(measured, 1.0),
        top_failures: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::MockCommandRunner;

    #[tokio::test]
    async fn test_should_read_native_id_and_status() {
        let runner = MockCommandRunner::success(
            r#"[{"workflow_run_id":"62e8e5c4750542959006d3e0db180b6f",
                 "head_branch":"test/branch","status":"RUNNING","start_time":1700000000000,"end_time":0}]"#,
        );
        let provider = GitCodePipelineProvider {
            repo: "owner/repo".into(),
            runner: runner.clone(),
        };

        let items = provider.status("test/branch").await.unwrap();
        let run = &items[0];
        assert_eq!(run.id.to_string(), "62e8e5c4750542959006d3e0db180b6f");
        assert_eq!(run.status, PipelineStatusEnum::Running);
        assert!(run.created_at.is_some());
        assert!(run.updated_at.is_none());
        assert_eq!(
            runner.recorded_calls()[0].1,
            [
                "actions",
                "run",
                "list",
                "-R",
                "owner/repo",
                "--branch",
                "test/branch",
                "--json",
                "--limit",
                "30"
            ]
        );
    }

    #[tokio::test]
    async fn test_should_return_empty_status_when_no_runs_exist() {
        let provider = GitCodePipelineProvider {
            repo: "owner/repo".into(),
            runner: MockCommandRunner::success("[]"),
        };
        assert!(provider.status("main").await.unwrap().is_empty());
    }

    #[test]
    fn test_should_only_report_terminal_runs_in_time_window() {
        let runs: Vec<ActionsRun> = serde_json::from_str(r#"[
            {"workflow_run_id":"a","head_branch":"main","status":"COMPLETED","start_time":1700000000000,"end_time":1700000001000},
            {"workflow_run_id":"b","head_branch":"main","status":"FAILED","start_time":1700000000000,"end_time":1700000003000},
            {"workflow_run_id":"c","head_branch":"main","status":"RUNNING","start_time":1700000000000},
            {"workflow_run_id":"d","head_branch":"main","status":"COMPLETED","start_time":1600000000000,"end_time":1600000003000},
            {"workflow_run_id":"e","head_branch":"main","status":"FAILED"}
        ]"#).unwrap();
        let cutoff = Timestamp::from_millisecond(1_650_000_000_000).unwrap();

        let report = summarize(runs.into_iter().map(PipelineStatus::from), cutoff);
        assert_eq!(report.total_runs, 2);
        assert!((report.success_rate - 0.5).abs() < f64::EPSILON);
        assert!((report.avg_duration_secs - 2.0).abs() < f64::EPSILON);
    }
    #[tokio::test]
    async fn test_should_read_jobs_by_string_run_id() {
        let runner = MockCommandRunner::success(
            r#"[{"id":"native-job","name":"smoke","status":"COMPLETED",
                 "start_time":1700000000000,"end_time":1700000001000}]"#,
        );
        let provider = GitCodePipelineProvider {
            repo: "owner/repo".into(),
            runner: runner.clone(),
        };
        let jobs = provider
            .jobs(&PipelineId::Text("native-run".into()))
            .await
            .unwrap();

        assert_eq!(jobs[0].id, PipelineId::Text("native-job".into()));
        assert!(jobs[0].started_at.is_some());
        assert!(jobs[0].completed_at.is_some());
        assert_eq!(
            runner.recorded_calls()[0].1,
            [
                "actions",
                "job",
                "list",
                "native-run",
                "-R",
                "owner/repo",
                "--json"
            ]
        );
    }

    #[test]
    fn test_should_decode_job_log_zip_with_a_size_limit() {
        use std::io::Write;

        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        writer
            .start_file("step.log", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"smoke passed").unwrap();
        let archive = writer.finish().unwrap().into_inner();

        let mut logs = String::new();
        assert!(append_job_logs(128, archive.clone(), &mut logs).is_ok());
        assert_eq!(logs, "step.log\nsmoke passed\n");
        assert!(append_job_logs(2, archive, &mut String::new()).is_err());
        assert!(append_job_logs(128, b"not a ZIP".to_vec(), &mut String::new()).is_err());
    }
}
