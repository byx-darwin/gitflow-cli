//! `rgf pr` 子命令实现。
//!
//! 提供 Pull Request 的创建、列表、查看、关闭、重新打开、评论、
//! 合并、检出、标记就绪/草稿、同步等功能。
//! Phase 1 仅支持 JSON 输出。

use clap::Subcommand;
use gitflow_core::{
    CliOutput,
    pr::{CreatePrArgs, ListPrArgs, PrProvider},
    types::{MergeStrategy, State},
};
use gitflow_gitcode::GitCodePrProvider;
use gitflow_github::GitHubPrProvider;
use gitflow_gitlab::GitLabMrProvider;
use is_terminal::IsTerminal;

use crate::{
    OutputFormat,
    commands::shared::{list_args::validate_limit, output::print_list_output},
};

/// PR 子命令集合。
///
/// 支持 `create`、`list`、`view`、`close`、`reopen`、`comment`、
/// `merge`、`checkout`、`ready`、`wip`、`sync`、`diff`、`patch` 操作。
#[derive(Debug, Subcommand)]
pub enum PrCommand {
    /// Compile and run a read-only typed PR query.
    Search(super::query_search::SearchArgs),
    /// 创建一条新的 Pull Request。
    Create {
        /// PR 标题（必填）。
        #[arg(long)]
        title: String,

        /// 来源分支（可选，默认为当前 git 分支）。
        #[arg(long)]
        head: Option<String>,

        /// 目标分支（可选，默认探测仓库配置的默认分支，探测失败时需显式指定）。
        #[arg(long)]
        base: Option<String>,

        /// PR 正文（可选，与 `--body-file` 二选一）。
        #[arg(long)]
        body: Option<String>,

        /// 从文件读取 PR 正文（可选）。
        #[arg(long = "body-file")]
        body_file: Option<String>,

        /// 是否以草稿方式创建。
        #[arg(long)]
        draft: bool,

        /// 目标仓库（`owner/name` 格式，可选，默认为当前仓库）。
        #[arg(long)]
        repo: Option<String>,

        /// 合并 PR 时自动关闭的 Issue 编号（可多次指定）。
        #[arg(long = "closes", alias = "fixes")]
        closes: Vec<u64>,

        /// 挂载的 milestone（编号或标题，可选）。
        #[arg(long)]
        milestone: Option<String>,
    },

    /// 列出 Pull Request。
    List {
        /// 按状态过滤（`open`、`closed` 或 `all`）。
        #[arg(long)]
        state: Option<String>,

        /// 返回数量上限。
        #[arg(long)]
        limit: Option<u32>,
    },

    /// 查看单个 Pull Request 详情。
    View {
        /// PR 编号。
        number: u64,
    },

    /// Read-only, optional semantic PR review precheck.
    Precheck {
        /// Reviewed PR JSON with bounded file patches, not the raw platform envelope.
        #[arg(long)]
        input: String,
        /// Saved typed decision response for offline replay.
        #[arg(long, conflicts_with = "live")]
        response: Option<String>,
        /// Explicitly call the configured Jev provider.
        #[arg(long)]
        live: bool,
        /// Permit live provider use for a private or unknown-visibility repository.
        #[arg(long, requires = "live")]
        allow_private: bool,
    },

    /// 关闭 Pull Request。
    Close {
        /// PR 编号。
        number: u64,
    },

    /// 重新打开 Pull Request。
    Reopen {
        /// PR 编号。
        number: u64,
    },

    /// 评论 Pull Request。
    Comment {
        /// PR 编号。
        number: u64,

        /// 评论正文（可选，与 `--body-file` 二选一）。
        #[arg(long)]
        body: Option<String>,

        /// 从文件读取评论正文（可选）。
        #[arg(long = "body-file")]
        body_file: Option<String>,
    },

    /// 合并 Pull Request。
    Merge {
        /// PR 编号。
        number: u64,

        /// 合并策略（`merge`、`squash` 或 `rebase`，默认为 `merge`）。
        #[arg(long)]
        strategy: Option<String>,

        /// 排队合并：由平台在必需检查/pipeline 通过后自动合并，调用立即返回。
        /// GitHub 与 GitLab 支持；GitCode 不支持并报错。
        #[arg(long, default_value_t = false)]
        auto: bool,
    },

    /// 在本地检出 Pull Request 的分支。
    Checkout {
        /// PR 编号。
        number: u64,
    },

    /// 将草稿 PR 标记为可审查状态。
    Ready {
        /// PR 编号。
        number: u64,
    },

    /// 将 PR 标记为草稿状态。
    Wip {
        /// PR 编号。
        number: u64,
    },

    /// 同步 PR 的分支（将 base 分支的最新变更合入 head 分支）。
    Sync {
        /// PR 编号。
        number: u64,
    },

    /// 获取 Pull Request 的差异（unified diff 格式）。
    Diff {
        /// PR 编号。
        number: u64,
    },

    /// 获取 Pull Request 的 patch（含邮件头信息）。
    Patch {
        /// PR 编号。
        number: u64,
    },

    /// 清理已合并 PR 的分支和 worktree。
    Cleanup {
        /// PR 编号列表（可多个）。
        #[arg(required = false)]
        numbers: Vec<u64>,

        /// 移除指定的 worktree 路径。
        #[arg(long)]
        worktree: Option<String>,

        /// 删除远程分支（默认：true）。
        #[arg(long, default_value = "true")]
        remote: bool,

        /// 删除本地分支（默认：true）。
        #[arg(long, default_value = "true")]
        local: bool,

        /// 强制删除未合并的分支。
        #[arg(long)]
        force: bool,

        /// 仅显示将执行的操作，不实际删除。
        #[arg(long)]
        dry_run: bool,

        /// 跳过 --merged/--closed 批量清理的确认提示（显式指定 PR 编号时本就不确认）。
        #[arg(long, short = 'y')]
        yes: bool,

        /// 清理所有已合并的 PR。
        #[arg(long, conflicts_with = "numbers")]
        merged: bool,

        /// 清理所有已关闭的 PR。
        #[arg(long, conflicts_with = "numbers")]
        closed: bool,
    },
}

/// 处理 `rgf pr` 子命令。
///
/// 根据 `platform` 选择对应的 PR 提供者，然后执行具体命令并输出结果。
/// 支持 `github`、`gitlab`、`gitcode` 三个平台，Phase 1 仅支持 JSON 输出格式。
///
/// # Errors
///
/// 返回错误当：
/// - 平台暂不支持。
/// - 底层 provider 调用失败。
/// - `--body` 与 `--body-file` 同时提供。
/// - `--body-file` 文件读取失败。
/// - `comment` 命令未提供评论正文。
/// - `merge` 的 `--strategy` 值非法。
/// - `--head` 未提供且无法检测到当前 git 分支。
/// - JSON 序列化失败。
#[allow(
    clippy::too_many_lines,
    reason = "Command dispatch: each match arm maps to one operation"
)]
pub async fn handle(
    command: PrCommand,
    platform: &str,
    repo: &str,
    remote_url: &str,
    output_format: OutputFormat,
) -> miette::Result<()> {
    if let PrCommand::Search(args) = &command {
        return super::query_search::handle(
            gitflow_core::query_filter::Target::Pr,
            args.clone(),
            platform,
            repo,
            remote_url,
        )
        .await;
    }
    if let PrCommand::Precheck {
        input,
        response,
        live,
        allow_private,
    } = &command
    {
        let report =
            super::pr_precheck::handle(input.clone(), response.clone(), *live, *allow_private)
                .await?;
        let output = CliOutput::success(report, "local", "pr precheck");
        return print_output(&output, &output_format);
    }
    let target_repo = match &command {
        PrCommand::Create {
            repo: Some(target), ..
        } => target.as_str(),
        _ => repo,
    };
    let provider: Box<dyn PrProvider> = match platform {
        "github" => Box::new(GitHubPrProvider::new(target_repo)),
        "gitlab" => {
            if remote_url.is_empty() || target_repo != repo {
                Box::new(GitLabMrProvider::new(target_repo))
            } else {
                Box::new(GitLabMrProvider::with_remote_url(repo, remote_url))
            }
        }
        "gitcode" => Box::new(GitCodePrProvider::new(target_repo)),
        other => {
            return Err(miette::miette!(
                "Platform '{other}' not yet supported for pr commands"
            ));
        }
    };

    match command {
        PrCommand::Search(_) => return Err(miette::miette!("invalid search dispatch")),
        PrCommand::Precheck { .. } => return Err(miette::miette!("invalid precheck dispatch")),
        PrCommand::Create {
            title,
            head,
            base,
            body,
            body_file,
            draft,
            repo: target_repo,
            closes,
            milestone,
        } => {
            let resolved_body = resolve_body(body, body_file)?;
            let resolved_head = resolve_head(head)?;
            let resolved_base = match base {
                Some(b) => b,
                None => provider.default_branch().await.map_err(|e| {
                    miette::miette!("Cannot determine default branch: {e}. Specify --base.")
                })?,
            };

            let args = CreatePrArgs {
                title,
                body: resolved_body,
                head: resolved_head,
                base: resolved_base,
                draft,
                repo: target_repo,
                closes_issues: closes,
                milestone,
            };
            let pr = provider
                .create(args)
                .await
                .map_err(|e| miette::miette!("Failed to create pr: {e}"))?;
            let output = CliOutput::success(pr, platform, "pr create");
            print_output(&output, &output_format)?;
        }
        PrCommand::List { state, limit } => {
            let parsed_state = state
                .as_deref()
                .map(|s| match s {
                    "open" => Ok(State::Open),
                    "closed" => Ok(State::Closed),
                    "all" => Ok(State::All),
                    other => Err(crate::errors::UserInputError::new(format!(
                        "Invalid state '{other}'. Expected 'open', 'closed', or 'all'."
                    ))),
                })
                .transpose()?;
            let limit = validate_limit(limit)?;

            let args = ListPrArgs {
                state: parsed_state,
                limit,
            };
            let paged = provider
                .list(args)
                .await
                .map_err(|e| miette::miette!("Failed to list prs: {e}"))?;
            let (items, meta) = paged.into_parts();
            print_list_output(items, meta, platform, "pr list", &output_format)?;
        }
        PrCommand::View { number } => {
            let pr = provider
                .view(number)
                .await
                .map_err(|e| miette::miette!("Failed to view pr #{number}: {e}"))?;
            let output = CliOutput::success(pr, platform, "pr view");
            print_output(&output, &output_format)?;
        }
        PrCommand::Close { number } => {
            let pr = provider
                .close(number)
                .await
                .map_err(|e| miette::miette!("Failed to close pr #{number}: {e}"))?;
            let output = CliOutput::success(pr, platform, "pr close");
            print_output(&output, &output_format)?;
        }
        PrCommand::Reopen { number } => {
            let pr = provider
                .reopen(number)
                .await
                .map_err(|e| miette::miette!("Failed to reopen pr #{number}: {e}"))?;
            let output = CliOutput::success(pr, platform, "pr reopen");
            print_output(&output, &output_format)?;
        }
        PrCommand::Comment {
            number,
            body,
            body_file,
        } => {
            let resolved_body = resolve_comment_body(body, body_file)?;
            let comment = provider
                .comment(number, &resolved_body)
                .await
                .map_err(|e| miette::miette!("Failed to comment on pr #{number}: {e}"))?;
            let output = CliOutput::success(comment, platform, "pr comment");
            print_output(&output, &output_format)?;
        }
        PrCommand::Merge {
            number,
            strategy,
            auto,
        } => {
            let parsed_strategy = match strategy.as_deref() {
                Some("merge") => Some(MergeStrategy::Merge),
                Some("squash") => Some(MergeStrategy::Squash),
                Some("rebase") => Some(MergeStrategy::Rebase),
                None => None,
                Some(other) => {
                    return Err(miette::miette!(
                        "Invalid merge strategy '{other}'. Expected 'merge', 'squash', or \
                         'rebase'."
                    ));
                }
            };
            let result = provider
                .merge(number, parsed_strategy, auto)
                .await
                .map_err(|e| miette::miette!("Failed to merge pr #{number}: {e}"))?;
            let output = CliOutput::success(result, platform, "pr merge");
            print_output(&output, &output_format)?;
        }
        PrCommand::Checkout { number } => {
            provider
                .checkout(number)
                .await
                .map_err(|e| miette::miette!("Failed to checkout pr #{number}: {e}"))?;
            let result = serde_json::json!({
                "number": number,
                "checked_out": true,
            });
            let output = CliOutput::success(result, platform, "pr checkout");
            print_output(&output, &output_format)?;
        }
        PrCommand::Ready { number } => {
            let pr = provider
                .mark_ready(number)
                .await
                .map_err(|e| miette::miette!("Failed to mark pr #{number} as ready: {e}"))?;
            let output = CliOutput::success(pr, platform, "pr ready");
            print_output(&output, &output_format)?;
        }
        PrCommand::Wip { number } => {
            let pr = provider
                .mark_wip(number)
                .await
                .map_err(|e| miette::miette!("Failed to mark pr #{number} as draft: {e}"))?;
            let output = CliOutput::success(pr, platform, "pr wip");
            print_output(&output, &output_format)?;
        }
        PrCommand::Sync { number } => {
            provider
                .sync_branch(number)
                .await
                .map_err(|e| miette::miette!("Failed to sync pr #{number} branch: {e}"))?;
            let result = serde_json::json!({
                "number": number,
                "synced": true,
            });
            let output = CliOutput::success(result, platform, "pr sync");
            print_output(&output, &output_format)?;
        }
        PrCommand::Diff { number } => {
            let diff = provider
                .diff(number)
                .await
                .map_err(|e| miette::miette!("Failed to get diff for pr #{number}: {e}"))?;
            let output = CliOutput::success(
                serde_json::json!({ "number": number, "diff": diff }),
                platform,
                "pr diff",
            );
            print_output(&output, &output_format)?;
        }
        PrCommand::Patch { number } => {
            let patch = provider
                .patch(number)
                .await
                .map_err(|e| miette::miette!("Failed to get patch for pr #{number}: {e}"))?;
            let output = CliOutput::success(
                serde_json::json!({ "number": number, "patch": patch }),
                platform,
                "pr patch",
            );
            print_output(&output, &output_format)?;
        }
        PrCommand::Cleanup {
            numbers,
            worktree,
            remote,
            local,
            force,
            dry_run,
            yes,
            merged,
            closed,
        } => {
            let args = gitflow_core::cleanup::CleanupArgs {
                numbers,
                merged,
                closed,
                worktree,
                remote,
                local,
                force,
                dry_run,
                yes,
            };

            if args.merged || args.closed {
                let plan = if args.merged {
                    gitflow_core::cleanup::CleanupService::plan_merged(&*provider)
                        .await
                        .map_err(|e| miette::miette!("Failed to plan merged PR cleanup: {e}"))?
                } else {
                    gitflow_core::cleanup::CleanupService::plan_closed(&*provider)
                        .await
                        .map_err(|e| miette::miette!("Failed to plan closed PR cleanup: {e}"))?
                };

                if plan.truncated {
                    eprintln!(
                        "警告：仓库中还有更多符合条件的 PR 未被纳入本次计划（已达到分页上限）。"
                    );
                }

                if !args.yes
                    && !args.dry_run
                    && !confirm_cleanup(plan.targets.len(), plan.truncated)?
                {
                    eprintln!("已取消，未删除任何内容。");
                    return Ok(());
                }

                let truncated = plan.truncated;
                let limit = plan.limit;
                let results =
                    gitflow_core::cleanup::CleanupService::execute_plan(&*provider, &args, &plan)
                        .await
                        .map_err(|e| miette::miette!("Failed to execute PR cleanup plan: {e}"))?;

                // `truncated`/`limit` below describe the underlying closed-PR
                // listing that produced `plan`, NOT `results`/`data`: `data` is
                // already filtered down from that listing (e.g. to the merged
                // subset for `--merged`), so its length can differ from
                // `limit` even when `truncated` is `false`. Do not read this
                // pagination block as a claim about `data.len()`.
                let meta = cleanup_pagination_meta(truncated, limit, results.len());
                let output =
                    gitflow_core::CliOutput::success_paged(results, meta, platform, "pr cleanup");
                print_cleanup_results(output, &output_format)?;
            } else {
                let results = gitflow_core::cleanup::CleanupService::cleanup(&*provider, &args)
                    .await
                    .map_err(|e| miette::miette!("Failed to cleanup PRs: {e}"))?;

                let output = CliOutput::success(results, platform, "pr cleanup");
                print_cleanup_results(output, &output_format)?;
            }
        }
    }

    Ok(())
}

/// 为批量清理（`--merged`/`--closed`）的 JSON 输出构造 [`gitflow_core::PaginationMeta`]。
///
/// `truncated` 与 `limit` 描述的是产生 [`gitflow_core::cleanup::CleanupPlan`] 的那次
/// 底层已关闭 PR 列表查询，**不是** `data`（即 `returned`）：`data` 已经从该列表里
/// 按 `--merged`/`--closed` 过滤出一个子集，其长度可以小于 `limit`，即便
/// `truncated` 为 `false`。调用方不得把这个分页块读成对 `data.len()` 的断言。
#[must_use]
pub fn cleanup_pagination_meta(
    truncated: bool,
    limit: u32,
    returned: usize,
) -> gitflow_core::PaginationMeta {
    gitflow_core::PaginationMeta {
        truncated,
        returned,
        limit,
    }
}

fn print_cleanup_results(
    mut output: CliOutput<Vec<gitflow_core::cleanup::CleanupResult>>,
    format: &OutputFormat,
) -> miette::Result<()> {
    let failed = output
        .data
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter(|r| r.error.is_some())
        .count();
    if failed > 0 {
        output.success = false;
        output.error = Some(gitflow_core::output::CliError::new(
            "CLEANUP_FAILED",
            format!("{failed} cleanup operations failed"),
        ));
    }
    print_output(&output, format)?;
    if failed > 0 {
        return Err(miette::miette!("{failed} cleanup operations failed"));
    }
    Ok(())
}

/// 构造批量清理（`--merged`/`--closed`）的确认提示文案。
///
/// `count` 为计划清理的 PR 数量；`truncated` 为真时说明底层列表已触顶分页上限，
/// 仓库中还有更多符合条件的 PR 未被纳入本次计划。
#[must_use]
pub fn cleanup_confirmation_prompt(count: usize, truncated: bool) -> String {
    let mut prompt = format!("即将清理 {count} 个 PR 的远程分支、本地分支与 worktree，是否继续？");
    if truncated {
        prompt.push_str(" 注意：仓库中还有更多符合条件的 PR 未被纳入本次计划（已达到分页上限）。");
    }
    prompt
}

/// 在删除任何东西之前，为批量清理（`--merged`/`--closed`）请求用户确认。
///
/// 要求 stdin 与 stderr **都**是 TTY：提示写到 stderr，答案从 stdin 读取，
/// 只检查其中一个会被 `yes | rgf pr cleanup --merged` 这类管道绕过。
/// 任一端不是 TTY 时直接返回错误，不挂起等待输入，也不默认放行。
///
/// # Errors
///
/// - stdin 或 stderr 不是 TTY 时返回错误，提示改用 `--yes`。
/// - 读取 stdin 失败时返回错误。
fn confirm_cleanup(count: usize, truncated: bool) -> miette::Result<bool> {
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(miette::miette!(
            "Refusing to prompt for confirmation in a non-interactive session; re-run with --yes \
             to skip confirmation."
        ));
    }

    let prompt = cleanup_confirmation_prompt(count, truncated);
    eprint!("{prompt} [y/N] ");
    let _ = std::io::Write::flush(&mut std::io::stderr());

    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    confirm_cleanup_with_reader(&mut reader)
}

/// Testable core of [`confirm_cleanup`] — reads one line from any `BufRead`
/// source and decides yes/no. Contains no TTY logic, so it can be exercised
/// directly by tests without a real terminal.
///
/// Empty input (bare Enter) and EOF both resolve to `false`: this is a
/// `[y/N]` prompt guarding an irreversible bulk deletion, so the default must
/// stay "no".
///
/// # Errors
///
/// Returns an error if reading from `reader` fails.
fn confirm_cleanup_with_reader(reader: &mut impl std::io::BufRead) -> miette::Result<bool> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| miette::miette!("Failed to read confirmation: {e}"))?;
    Ok(cleanup_confirm_answer(&line))
}

/// Parse one line of user input into a yes/no answer for the cleanup prompt.
///
/// Accepts `y`/`yes` (case-insensitive, surrounding whitespace ignored) as
/// `true`; everything else — including an empty line — is `false`.
#[must_use]
fn cleanup_confirm_answer(line: &str) -> bool {
    matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

/// 解析 `--body` 与 `--body-file` 参数。
///
/// 当提供 `--body-file` 时从文件读取内容。
///
/// # Errors
///
/// - 当同时提供 `--body` 与 `--body-file` 时返回错误。
/// - 当文件读取失败时返回错误。
#[allow(
    clippy::disallowed_methods,
    reason = "Sync file read; called from async handler but file body input is small and local"
)]
fn resolve_body(body: Option<String>, body_file: Option<String>) -> miette::Result<Option<String>> {
    if body.is_some() && body_file.is_some() {
        return Err(miette::miette!(
            "Cannot specify both --body and --body-file"
        ));
    }
    if let Some(path) = body_file {
        let content = std::fs::read_to_string(&path)
            .map_err(|e| miette::miette!("Failed to read body file '{path}': {e}"))?;
        return Ok(Some(content));
    }
    Ok(body)
}

/// 解析评论正文，要求必须提供 `--body` 或 `--body-file` 之一。
///
/// # Errors
///
/// - 当两者都未提供时返回错误。
/// - 当同时提供两者时返回错误。
/// - 当文件读取失败时返回错误。
fn resolve_comment_body(body: Option<String>, body_file: Option<String>) -> miette::Result<String> {
    let resolved = resolve_body(body, body_file)?;
    resolved.ok_or_else(|| miette::miette!("Comment body is required. Use --body or --body-file."))
}

/// 解析 `--head` 参数。
///
/// 当未提供时，通过 `git branch --show-current` 检测当前分支。
///
/// # Errors
///
/// - 当 `--head` 未提供且无法通过 git 检测到当前分支时返回错误。
#[allow(
    clippy::disallowed_types,
    reason = "Quick sync `git` call; converting to async adds overhead disproportionate to the \
              work"
)]
fn resolve_head(head: Option<String>) -> miette::Result<String> {
    if let Some(branch) = head {
        return Ok(branch);
    }

    let output = std::process::Command::new("git")
        .args(["branch", "--show-current"])
        .output()
        .map_err(|e| miette::miette!("Failed to detect current git branch: {e}"))?;

    if !output.status.success() {
        return Err(miette::miette!(
            "Could not detect current branch. Use --head to specify explicitly."
        ));
    }

    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if branch.is_empty() {
        return Err(miette::miette!(
            "Current git HEAD is detached. Use --head to specify the source branch explicitly."
        ));
    }

    Ok(branch)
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
    use clap::Parser;

    use super::*;

    #[test]
    fn test_should_resolve_body_with_body_only() {
        let result = resolve_body(Some("hello".into()), None);
        assert!(result.is_ok());
        assert_eq!(result.expect("already checked"), Some("hello".into()));
    }

    #[test]
    fn test_should_resolve_body_with_none() {
        let result = resolve_body(None, None);
        assert!(result.is_ok());
        assert_eq!(result.expect("already checked"), None);
    }

    #[test]
    fn test_should_resolve_body_from_file() {
        let file = tempfile::NamedTempFile::new().expect("create temp file");
        std::fs::write(file.path(), "pr body from file").expect("write temp file");
        let result = resolve_body(None, Some(file.path().to_string_lossy().into_owned()));
        assert!(result.is_ok());
        assert_eq!(
            result.expect("already checked"),
            Some("pr body from file".into())
        );
    }

    #[test]
    fn test_should_error_on_missing_body_file() {
        let result = resolve_body(None, Some("/nonexistent/path/body.md".into()));
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("Failed to read body file"));
    }

    #[test]
    fn test_should_reject_both_body_and_body_file() {
        let result = resolve_body(Some("hello".into()), Some("/tmp/body.md".into()));
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("Cannot specify both"));
    }

    #[test]
    fn test_should_require_comment_body() {
        let result = resolve_comment_body(None, None);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("Comment body is required"));
    }

    #[test]
    fn test_should_resolve_comment_body_with_body() {
        let result = resolve_comment_body(Some("LGTM".into()), None);
        assert!(result.is_ok());
        assert_eq!(result.expect("already checked"), "LGTM");
    }

    #[test]
    fn test_should_resolve_head_with_explicit_value() {
        let result = resolve_head(Some("feature/my-branch".into()));
        assert!(result.is_ok());
        assert_eq!(result.expect("already checked"), "feature/my-branch");
    }

    #[test]
    fn test_should_print_json_output() {
        let value = serde_json::json!({"number": 1, "title": "test"});
        let result = print_output(&value, &OutputFormat::Json);
        assert!(result.is_ok());
    }

    #[test]
    fn test_should_accept_text_output() {
        let value = serde_json::json!({"number": 1});
        let result = print_output(&value, &OutputFormat::Text);
        assert!(result.is_ok());
    }

    // --- PrCommand 解析测试 ---

    #[test]
    fn test_should_parse_read_only_pr_precheck() {
        let cli = crate::Cli::try_parse_from([
            "rgf",
            "pr",
            "precheck",
            "--input",
            "/tmp/pr.json",
            "--live",
            "--allow-private",
        ])
        .expect("parse");
        assert!(matches!(
            cli.command,
            crate::Commands::Pr(PrCommand::Precheck {
                live: true,
                allow_private: true,
                ..
            })
        ));
    }

    #[test]
    fn test_should_parse_pr_close() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "close", "42"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Close { number }) => {
                assert_eq!(number, 42);
            }
            _ => panic!("Expected PrCommand::Close"),
        }
    }

    #[test]
    fn test_should_parse_pr_reopen() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "reopen", "7"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Reopen { number }) => {
                assert_eq!(number, 7);
            }
            _ => panic!("Expected PrCommand::Reopen"),
        }
    }

    #[test]
    fn test_should_parse_pr_comment_with_body() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "comment", "10", "--body", "LGTM"])
            .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Comment {
                number,
                body,
                body_file,
            }) => {
                assert_eq!(number, 10);
                assert_eq!(body, Some("LGTM".into()));
                assert!(body_file.is_none());
            }
            _ => panic!("Expected PrCommand::Comment"),
        }
    }

    #[test]
    fn test_should_parse_pr_merge_with_strategy() {
        use clap::Parser;
        let cli =
            crate::Cli::try_parse_from(["gitflow", "pr", "merge", "5", "--strategy", "squash"])
                .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Merge {
                number,
                strategy,
                auto,
            }) => {
                assert_eq!(number, 5);
                assert_eq!(strategy, Some("squash".into()));
                assert!(!auto, "auto must default to false");
            }
            _ => panic!("Expected PrCommand::Merge"),
        }
    }

    #[test]
    fn test_should_parse_pr_merge_without_strategy() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "merge", "3"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Merge {
                number,
                strategy,
                auto,
            }) => {
                assert_eq!(number, 3);
                assert!(strategy.is_none());
                assert!(!auto, "auto must default to false");
            }
            _ => panic!("Expected PrCommand::Merge"),
        }
    }

    #[test]
    fn test_should_parse_pr_merge_with_auto() {
        use clap::Parser;
        let cli =
            crate::Cli::try_parse_from(["gitflow", "pr", "merge", "7", "--auto"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Merge { auto, number, .. }) => {
                assert_eq!(number, 7);
                assert!(auto, "--auto must set auto to true");
            }
            _ => panic!("Expected PrCommand::Merge"),
        }
    }

    #[test]
    fn test_should_parse_pr_checkout() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "checkout", "15"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Checkout { number }) => {
                assert_eq!(number, 15);
            }
            _ => panic!("Expected PrCommand::Checkout"),
        }
    }

    #[test]
    fn test_should_parse_pr_ready() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "ready", "8"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Ready { number }) => {
                assert_eq!(number, 8);
            }
            _ => panic!("Expected PrCommand::Ready"),
        }
    }

    #[test]
    fn test_should_parse_pr_wip() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "wip", "12"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Wip { number }) => {
                assert_eq!(number, 12);
            }
            _ => panic!("Expected PrCommand::Wip"),
        }
    }

    #[test]
    fn test_should_parse_pr_sync() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "sync", "20"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Sync { number }) => {
                assert_eq!(number, 20);
            }
            _ => panic!("Expected PrCommand::Sync"),
        }
    }

    #[test]
    fn test_should_parse_pr_diff() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "diff", "42"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Diff { number }) => {
                assert_eq!(number, 42);
            }
            _ => panic!("Expected PrCommand::Diff"),
        }
    }

    #[test]
    fn test_should_parse_pr_patch() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "patch", "17"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Patch { number }) => {
                assert_eq!(number, 17);
            }
            _ => panic!("Expected PrCommand::Patch"),
        }
    }

    #[test]
    fn test_should_parse_pr_view() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "view", "42"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::View { number }) => {
                assert_eq!(number, 42);
            }
            _ => panic!("Expected PrCommand::View"),
        }
    }

    #[test]
    fn test_should_parse_pr_list_with_state() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow", "pr", "list", "--state", "open", "--limit", "20",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::List { state, limit }) => {
                assert_eq!(state, Some("open".into()));
                assert_eq!(limit, Some(20));
            }
            _ => panic!("Expected PrCommand::List"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_with_repo_and_head() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow",
            "pr",
            "create",
            "--title",
            "Feature PR",
            "--head",
            "feature/my-branch",
            "--base",
            "develop",
            "--repo",
            "org/repo",
            "--draft",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create {
                title,
                head,
                base,
                repo,
                draft,
                ..
            }) => {
                assert_eq!(title, "Feature PR");
                assert_eq!(head, Some("feature/my-branch".into()));
                assert_eq!(base, Some("develop".into()));
                assert_eq!(repo, Some("org/repo".into()));
                assert!(draft);
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_minimal() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "create", "--title", "Minimal PR"])
            .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create {
                title,
                head,
                base,
                draft,
                repo,
                ..
            }) => {
                assert_eq!(title, "Minimal PR");
                assert!(head.is_none());
                assert!(base.is_none());
                assert!(!draft);
                assert!(repo.is_none());
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_with_milestone() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow",
            "pr",
            "create",
            "--title",
            "Feature PR",
            "--milestone",
            "v1.0",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create { milestone, .. }) => {
                assert_eq!(milestone, Some("v1.0".to_string()));
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_without_milestone() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "create", "--title", "Feature PR"])
            .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create { milestone, .. }) => {
                assert!(milestone.is_none());
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_list_without_args() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "list"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::List { state, limit }) => {
                assert!(state.is_none());
                assert!(limit.is_none());
            }
            _ => panic!("Expected PrCommand::List"),
        }
    }

    #[test]
    fn test_should_accept_state_all_for_pr_list() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["rgf", "pr", "list", "--state", "all"]);
        assert!(cli.is_ok());
    }

    #[test]
    fn test_should_print_toon_output() {
        let value = serde_json::json!({"number": 1, "title": "test"});
        let result = print_output(&value, &OutputFormat::Toon);
        assert!(result.is_ok());
    }

    #[test]
    fn test_should_print_auto_output() {
        let value = serde_json::json!({"number": 1, "title": "test"});
        let result = print_output(&value, &OutputFormat::Auto);
        assert!(result.is_ok());
    }

    #[test]
    fn test_should_parse_pr_cleanup_single() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "cleanup", "172"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Cleanup { numbers, .. }) => {
                assert_eq!(numbers, vec![172]);
            }
            _ => panic!("Expected PrCommand::Cleanup"),
        }
    }

    #[test]
    fn test_should_parse_pr_cleanup_multiple() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "cleanup", "172", "173", "174"])
            .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Cleanup { numbers, .. }) => {
                assert_eq!(numbers, vec![172, 173, 174]);
            }
            _ => panic!("Expected PrCommand::Cleanup"),
        }
    }

    #[test]
    fn test_should_parse_pr_cleanup_with_worktree() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow",
            "pr",
            "cleanup",
            "172",
            "--worktree",
            ".claude/worktrees/feat-172",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Cleanup {
                numbers, worktree, ..
            }) => {
                assert_eq!(numbers, vec![172]);
                assert_eq!(worktree, Some(".claude/worktrees/feat-172".to_string()));
            }
            _ => panic!("Expected PrCommand::Cleanup"),
        }
    }

    #[test]
    fn test_should_parse_pr_cleanup_merged() {
        use clap::Parser;
        let cli =
            crate::Cli::try_parse_from(["gitflow", "pr", "cleanup", "--merged"]).expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Cleanup { merged, .. }) => {
                assert!(merged);
            }
            _ => panic!("Expected PrCommand::Cleanup"),
        }
    }

    // --- closes/issues argument parsing tests ---

    #[test]
    fn test_should_parse_pr_create_with_single_closes() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow", "pr", "create", "--title", "Feature", "--closes", "24",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create { closes, .. }) => {
                assert_eq!(closes, vec![24]);
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_with_multiple_closes() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow", "pr", "create", "--title", "Feature", "--closes", "24", "--closes", "23",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create { closes, .. }) => {
                assert_eq!(closes, vec![24, 23]);
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_with_fixes_alias() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([
            "gitflow", "pr", "create", "--title", "Feature", "--fixes", "42",
        ])
        .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create { closes, .. }) => {
                assert_eq!(closes, vec![42]);
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_parse_pr_create_without_closes() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["gitflow", "pr", "create", "--title", "Feature"])
            .expect("parse");
        match cli.command {
            crate::Commands::Pr(PrCommand::Create { closes, .. }) => {
                assert_eq!(closes, [] as [u64; 0]);
            }
            _ => panic!("Expected PrCommand::Create"),
        }
    }

    #[test]
    fn test_should_mention_count_in_cleanup_confirmation_prompt() {
        let prompt = cleanup_confirmation_prompt(7, false);
        assert!(prompt.contains('7'));
    }

    #[test]
    fn test_should_warn_about_more_prs_when_plan_truncated() {
        let truncated_prompt = cleanup_confirmation_prompt(1000, true);
        assert!(truncated_prompt.contains("更多"));

        let complete_prompt = cleanup_confirmation_prompt(3, false);
        assert!(!complete_prompt.contains("更多"));
    }

    #[test]
    fn test_should_surface_truncated_flag_in_cleanup_pagination_meta() {
        // Mirrors the shape of `pr cleanup`'s underlying closed-PR listing
        // hitting the cap: the plan says truncated, but `data` (returned) is
        // whatever survived the merged/closed filter — smaller than `limit`.
        let meta = cleanup_pagination_meta(true, 1000, 3);
        assert!(meta.truncated);
        assert_eq!(meta.limit, 1000);
        assert_eq!(meta.returned, 3);
    }

    #[test]
    fn test_should_not_report_truncated_when_plan_was_not_truncated() {
        let meta = cleanup_pagination_meta(false, 1000, 3);
        assert!(!meta.truncated);
    }

    #[test]
    fn test_should_emit_pagination_truncated_in_cleanup_json_output_when_plan_truncated() {
        // Reproduces F-3: `rgf pr cleanup --output json` must carry an in-band
        // truncation signal, not just the stderr warning.
        let meta = cleanup_pagination_meta(true, 1000, 3);
        let results: Vec<gitflow_core::cleanup::CleanupResult> = Vec::new();
        let output = gitflow_core::CliOutput::success_paged(results, meta, "github", "pr cleanup");
        let json = serde_json::to_value(&output).expect("serialize cleanup output");
        assert_eq!(json["pagination"]["truncated"], serde_json::json!(true));
        assert_eq!(json["success"], serde_json::json!(true));
    }

    #[test]
    fn test_should_accept_lowercase_y_as_yes() {
        assert!(cleanup_confirm_answer("y\n"));
    }

    #[test]
    fn test_should_accept_uppercase_y_as_yes() {
        assert!(cleanup_confirm_answer("Y\n"));
    }

    #[test]
    fn test_should_accept_lowercase_yes_as_yes() {
        assert!(cleanup_confirm_answer("yes\n"));
    }

    #[test]
    fn test_should_accept_uppercase_yes_as_yes() {
        assert!(cleanup_confirm_answer("YES\n"));
    }

    #[test]
    fn test_should_accept_y_with_surrounding_whitespace_as_yes() {
        assert!(cleanup_confirm_answer(" y \n"));
    }

    #[test]
    fn test_should_treat_n_as_no() {
        assert!(!cleanup_confirm_answer("n\n"));
    }

    #[test]
    fn test_should_treat_empty_line_as_no() {
        // Bare Enter at the prompt: `read_line` returns "\n".
        assert!(!cleanup_confirm_answer("\n"));
    }

    #[test]
    fn test_should_treat_eof_as_no() {
        // `read_line` on EOF (no more input) leaves the buffer empty.
        assert!(!cleanup_confirm_answer(""));
    }

    #[test]
    fn test_should_treat_eof_as_no_through_reader() {
        let mut reader: &[u8] = b"";
        let answer = confirm_cleanup_with_reader(&mut reader).expect("EOF read should not error");
        assert!(!answer);
    }

    #[test]
    fn test_should_accept_yes_through_reader() {
        let mut reader: &[u8] = b"yes\n";
        let answer = confirm_cleanup_with_reader(&mut reader).expect("read should not error");
        assert!(answer);
    }
}
