//! `rgf pipeline` 子命令实现。
//!
//! 提供流水线状态查询、日志获取、任务列表、健康报告等功能，
//! 支持通过 clap 解析参数后调用对应平台的 [`PipelineProvider`] 实现。
//! Phase 1 仅支持 JSON 输出。

use clap::Subcommand;
use gitflow_core::{
    CliOutput,
    pipeline::{PipelineId, PipelineProvider},
};
use gitflow_gitcode::GitCodePipelineProvider;
use gitflow_github::GitHubPipelineProvider;
use gitflow_gitlab::GitLabPipelineProvider;

use crate::OutputFormat;

/// Pipeline 子命令集合。
///
/// 支持 `status`、`logs`、`jobs`、`report` 操作。
#[derive(Debug, Subcommand)]
pub enum PipelineCommand {
    /// Read-only classification and grouping of reviewed failure excerpts.
    AnalyzeFailures {
        /// Reviewed bounded failure JSON, not the raw pipeline log response.
        #[arg(long)]
        input: String,
        /// Saved typed decision response for offline replay.
        #[arg(long, conflicts_with = "live")]
        response: Option<String>,
        /// Explicitly call the configured Jev provider.
        #[arg(long)]
        live: bool,
    },
    /// 列出指定分支的流水线运行状态。
    Status {
        /// 分支名称（默认 `main`）。
        #[arg(long, default_value = "main")]
        branch: String,
    },

    /// 查看指定流水线的日志。
    Logs {
        /// 流水线 ID。
        #[arg(long)]
        pipeline_id: String,
    },

    /// 列出指定流水线包含的任务。
    Jobs {
        /// 流水线 ID。
        #[arg(long)]
        pipeline_id: String,
    },

    /// 生成流水线健康报告。
    Report {
        /// 分支名称（默认 `main`）。
        #[arg(long, default_value = "main")]
        branch: String,

        /// 统计天数（默认 30）。
        #[arg(long, default_value = "30")]
        days: u32,
    },
}

/// 处理 `rgf pipeline` 子命令。
///
/// 根据 `platform` 选择对应的 Pipeline 提供者，然后执行具体命令并输出结果。
/// 支持 `github`、`gitlab`、`gitcode` 三个平台，Phase 1 仅支持 JSON 输出格式。
///
/// # Errors
///
/// 返回错误当：
/// - 平台暂不支持。
/// - 底层 provider 调用失败。
/// - JSON 序列化失败。
pub async fn handle(
    command: PipelineCommand,
    platform: &str,
    repo: &str,
    remote_url: &str,
    output_format: OutputFormat,
) -> miette::Result<()> {
    if let PipelineCommand::AnalyzeFailures {
        input,
        response,
        live,
    } = &command
    {
        let report =
            super::pipeline_failure::handle(input.clone(), response.clone(), *live).await?;
        let output = CliOutput::success(report, "local", "pipeline analyze-failures");
        return print_output(&output, &output_format);
    }
    let provider: Box<dyn PipelineProvider> = match platform {
        "github" => Box::new(GitHubPipelineProvider::new(repo)),
        "gitlab" => {
            if remote_url.is_empty() {
                Box::new(GitLabPipelineProvider::new(repo))
            } else {
                Box::new(GitLabPipelineProvider::with_remote_url(repo, remote_url))
            }
        }
        "gitcode" => Box::new(GitCodePipelineProvider::new(repo)),
        other => {
            return Err(miette::miette!(
                "Platform '{other}' not yet supported for pipeline commands"
            ));
        }
    };

    match command {
        PipelineCommand::AnalyzeFailures { .. } => {
            return Err(miette::miette!("invalid analysis dispatch"));
        }
        PipelineCommand::Status { branch } => {
            let result = provider.status(&branch).await.map_err(|e| {
                miette::miette!("Failed to get pipeline status for '{branch}': {e}")
            })?;
            let output = CliOutput::success(result, platform, "pipeline status");
            print_output(&output, &output_format)?;
        }
        PipelineCommand::Logs { pipeline_id } => {
            let pipeline_id = parse_pipeline_id(platform, pipeline_id)?;
            let result = provider.logs(&pipeline_id).await.map_err(|e| {
                miette::miette!("Failed to get logs for pipeline {pipeline_id}: {e}")
            })?;
            let result_value = serde_json::json!({
                "pipeline_id": pipeline_id,
                "logs": result,
            });
            let output = CliOutput::success(result_value, platform, "pipeline logs");
            print_output(&output, &output_format)?;
        }
        PipelineCommand::Jobs { pipeline_id } => {
            let pipeline_id = parse_pipeline_id(platform, pipeline_id)?;
            let result = provider.jobs(&pipeline_id).await.map_err(|e| {
                miette::miette!("Failed to get jobs for pipeline {pipeline_id}: {e}")
            })?;
            let output = CliOutput::success(result, platform, "pipeline jobs");
            print_output(&output, &output_format)?;
        }
        PipelineCommand::Report { branch, days } => {
            let result = provider.report(&branch, days).await.map_err(|e| {
                miette::miette!("Failed to generate pipeline report for '{branch}': {e}")
            })?;
            let output = CliOutput::success(result, platform, "pipeline report");
            print_output(&output, &output_format)?;
        }
    }

    Ok(())
}

fn parse_pipeline_id(platform: &str, id: String) -> miette::Result<PipelineId> {
    if platform == "gitcode" && !id.trim().is_empty() {
        return Ok(PipelineId::Text(id));
    }

    id.parse()
        .map(PipelineId::Numeric)
        .map_err(|_| miette::miette!("Invalid pipeline ID '{id}' for {platform}"))
}

/// 根据输出格式打印结果。
///
/// Phase 1 仅支持 JSON（pretty-printed）。Text 格式暂未实现，返回错误。
///
/// # Errors
///
/// 返回错误当：
/// - JSON 序列化失败。
/// - 输出格式为 `Text`（Phase 1 不支持）。
fn print_output<T: serde::Serialize>(value: &T, format: &OutputFormat) -> miette::Result<()> {
    crate::commands::shared::output::print_output(value, format)
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "Test code: panic is acceptable for assertion failures"
)]
mod tests {
    use super::*;

    #[test]
    fn test_should_print_json_output() {
        let value = serde_json::json!({"pipeline_id": 1, "status": "success"});
        let result = print_output(&value, &OutputFormat::Json);
        assert!(result.is_ok());
    }

    #[test]
    fn test_should_accept_text_output() {
        let value = serde_json::json!({"number": 1});
        let result = print_output(&value, &OutputFormat::Text);
        assert!(result.is_ok());
    }

    #[test]
    fn test_should_print_toon_output() {
        let value = serde_json::json!({"pipeline_id": 1, "status": "success"});
        let result = print_output(&value, &OutputFormat::Toon);
        assert!(result.is_ok());
    }

    #[test]
    fn test_should_print_auto_output() {
        let value = serde_json::json!({"pipeline_id": 1, "status": "success"});
        let result = print_output(&value, &OutputFormat::Auto);
        assert!(result.is_ok());
    }

    // --- PipelineCommand 解析测试 ---

    #[test]
    fn test_should_parse_read_only_failure_analysis() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "rgf",
            "pipeline",
            "analyze-failures",
            "--input",
            "/tmp/failures.json",
            "--live",
        ])
        .expect("parse");
        assert!(matches!(
            cli.command,
            crate::Commands::Pipeline(PipelineCommand::AnalyzeFailures { live: true, .. })
        ));
    }

    #[test]
    fn test_should_parse_pipeline_status_default_branch() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pipeline", "status"]).expect("parse");
        match cli.command {
            crate::Commands::Pipeline(PipelineCommand::Status { branch }) => {
                assert_eq!(branch, "main");
            }
            _ => panic!("Expected PipelineCommand::Status"),
        }
    }

    #[test]
    fn test_should_parse_pipeline_status_with_branch() {
        use clap::Parser;
        let cli =
            crate::Cli::try_parse_from(["gitflow", "pipeline", "status", "--branch", "develop"])
                .expect("parse");
        match cli.command {
            crate::Commands::Pipeline(PipelineCommand::Status { branch }) => {
                assert_eq!(branch, "develop");
            }
            _ => panic!("Expected PipelineCommand::Status"),
        }
    }

    #[test]
    fn test_should_parse_pipeline_logs() {
        use clap::Parser;
        let cli =
            crate::Cli::try_parse_from(["gitflow", "pipeline", "logs", "--pipeline-id", "12345"])
                .expect("parse");
        match cli.command {
            crate::Commands::Pipeline(PipelineCommand::Logs { pipeline_id }) => {
                assert_eq!(pipeline_id, "12345");
            }
            _ => panic!("Expected PipelineCommand::Logs"),
        }
    }

    #[test]
    fn test_should_parse_pipeline_jobs() {
        use clap::Parser;
        let cli =
            crate::Cli::try_parse_from(["gitflow", "pipeline", "jobs", "--pipeline-id", "99"])
                .expect("parse");
        match cli.command {
            crate::Commands::Pipeline(PipelineCommand::Jobs { pipeline_id }) => {
                assert_eq!(pipeline_id, "99");
            }
            _ => panic!("Expected PipelineCommand::Jobs"),
        }
    }

    #[test]
    fn test_should_parse_pipeline_report_default() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pipeline", "report"]).expect("parse");
        match cli.command {
            crate::Commands::Pipeline(PipelineCommand::Report { branch, days }) => {
                assert_eq!(branch, "main");
                assert_eq!(days, 30);
            }
            _ => panic!("Expected PipelineCommand::Report"),
        }
    }

    #[test]
    fn test_should_parse_pipeline_report_with_args() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow",
            "pipeline",
            "report",
            "--branch",
            "release/1.0",
            "--days",
            "14",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pipeline(PipelineCommand::Report { branch, days }) => {
                assert_eq!(branch, "release/1.0");
                assert_eq!(days, 14);
            }
            _ => panic!("Expected PipelineCommand::Report"),
        }
    }
}
