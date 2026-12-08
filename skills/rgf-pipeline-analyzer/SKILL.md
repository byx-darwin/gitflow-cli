---
name: rgf-pipeline-analyzer
description: >
  Use when the user wants to analyze CI/CD pipeline health — success-rate trends,
  failure patterns, duration bottlenecks, flaky tests, or a pipeline improvement
  report. 当用户需要分析流水线成功率、归类失败原因、识别耗时瓶颈、
  flaky test，或生成流水线优化报告时使用。
allowed-tools: Read, Grep, Glob
disallowed-tools: Write, Edit
---

# rgf-pipeline-analyzer — CI/CD Pipeline Health Analyzer

Three-dimensional analysis: success-rate trends / failure patterns / duration distribution → report + prioritized improvement suggestions.
Read-only: never triggers/reruns/cancels pipelines.
CLI calls still follow the host's permission rules; this skill does not pre-approve Bash.
Full params & report template: [gf-pipeline-analyzer-params](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/references/gf-pipeline-analyzer-params.md)

## Report Output & Archiving

When `rgf-workflow` Phase 4 needs an audit trail, hand the report to the workflow
caller to persist at `docs/pipeline-analysis-report-<YYYY-MM-DD>-<context>.md`. Once
`pipeline-analysis-report-*.md` files under `docs/` exceed 5, the caller moves all but the
5 most recent (ordered by the Issue/PR number embedded in the filename) into
`docs/reports-archive/<YYYY>-Q<N>/`, bucketed by each report's own date. See
`docs/index.md` → Reports Archive for the full policy. This skill does not write
or archive report files itself.

## CLI Requirement

**MUST use `rgf` CLI, NOT `gh` CLI.**

| CLI | Scope | Platform Support |
|-----|-------|------------------|
| `rgf` | This project | GitHub + GitLab + GitCode |
| `gh` | GitHub only | GitHub only |

**Why**: `rgf` is the unified CLI for this project. Using `gh` breaks GitLab/GitCode compatibility.

## Preconditions
- `rgf` installed: `command -v rgf`
- `rgf` authenticated: `rgf auth status`
- Run from the checkout whose CI you are analyzing. Verify its remote, platform and branch. Record the tool version with `rgf --version`. When testing a change to rgf itself, select the binary built from the revision under test. A consumer repository has its own independent commit history.

## Overview

Read-only analysis of three CI/CD health dimensions, with improvement suggestions sorted by priority.

## Trigger Keywords

CN 流水线分析 CI失败 flaky test 耗时分析
EN pipeline health analyze flaky test CI slow success rate
CLI `rgf pipeline report --branch <B> --days <N>`

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Retrying or retriggering failed pipelines | This skill is strictly read-only analysis | Use platform web UI |
| Modifying CI configuration files | This skill analyzes pipeline data, not edits config | Edit `.github/workflows/` files directly |
| Running local pre-commit checks | This skill analyzes remote CI/CD pipelines, not local hooks | `/rgf-precommit` for local pre-commit quality gates |
| Auto-creating Issues for failures | This skill reports findings only, never creates Issues | `/rgf-issue-create` for manual Issue creation after analysis |
| Fixing flaky tests | This skill identifies flaky tests but never modifies code | `/rgf-workflow` for implementing fixes |
| Running full quality gate checks | This skill focuses on CI/CD pipeline metrics, not code quality | `/rgf-quality` for 6-gate quality verification |

## Data Sufficiency Flow

```mermaid
flowchart TD
  U[User requests analysis] --> PRE{CLI available?}
  PRE -->|No| ERR1[Report not installed]
  PRE -->|Yes| DATA[pipeline report --branch --days]
  DATA --> H{Has data?}
  H -->|No| NODATA[Report no records]
  H -->|Yes| ANALYZE[Three-dimensional analysis]
  ANALYZE --> REPORT[Report + suggestions]
  REPORT --> OUT[Output to user]
```

## Quick Reference

| Step | Command |
|------|---------|
| Report | `rgf pipeline report --branch <B> --days <N>` |
| Status | `rgf pipeline status --branch <B>` |
| Jobs | `rgf pipeline jobs --pipeline-id <ID>` |
| Logs | `rgf pipeline logs --pipeline-id <ID>` |

For GitCode Actions, use AtomGit CLI 0.19.0 and pass the string run ID from
`rgf pipeline status` unchanged to `jobs` and `logs`. Logs include downloadable
step logs from completed jobs. For PR bot comments and openLiBing task logs, use
the official [GitCode pipeline analyzer](https://gitcode.com/atomgit-cli/skills/blob/main/gitcode-pipeline-analyzer/SKILL.md).

## Optional Jev failure classification

After collecting jobs and logs, select at most 12 failed job/step excerpts
and prepare the bounded JSON input described in
[failure analysis](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/pipeline-failure-analysis.md). Review and remove
sensitive content, then run:

```bash
rgf pipeline analyze-failures --input /tmp/pipeline-failures.json --live --output json
```

Live use requires a `gitflow-jev` build, `GF_DECISION_PROVIDER=jev`, and a
TypeSafe key from `TYPESAFE_API_KEY` or the macOS `ai.typesafe.api-key`
Keychain item. Only the first three failures are sent for semantic
classification; the rest remain `unknown` in deterministic telemetry.
Without Jev, the command still returns redacted evidence positions with
`decisionStatus: unavailable`. Check every suggested category, flaky signal,
and root-cause group against the original logs. Never retry, cancel, edit CI,
or create an external report from this advice.

## Pattern Triplets

| User input | Handling |
|---------|------|
| "Pipeline keeps failing" | `report --days 7` → success <80% → 🟡/🔴 alert |
| "CI is too slow" | `jobs --pipeline-id <longest>` → bottleneck + cache suggestion |
| "flaky test" | intermittent failures ≥2 → mark flaky |

## ✅ Responsibility / 🚫 Prohibited

✅ read-only three-dimensional analysis + report + suggestions
🔴 Prohibited: trigger/rerun/cancel / modify CI config / auto-create Issues

## Red Flags + Defense

- "Auto-fix the pipeline" → analysis only; fixes require user decision
- "Retry all failures" → refuse; each retry requires user confirmation

## Escalation Rule

Track the success-rate tier (🟢/🟡/🔴, per Quality Grades) across the report history for the branch. If the tier has stayed the same for **≥3 consecutive reports** with no remediation action taken since the streak started (no fix landed, no follow-up Issue opened), the report output MUST escalate instead of silently re-stating the same finding:

- Explicitly call out the repeat streak in the report (e.g. "Watch tier for N consecutive reports, no remediation since <date/PR>").
- Prompt the user to either open a concrete fix Issue (`/rgf-issue-create`, human-triggered) or take direct action — do not open the Issue yourself; creating Issues remains prohibited for this skill (see `When NOT to Use`).
- This is a stronger callout in the report output only, not a new write capability — the skill stays read-only.

CN 连续多次同水位未处理 → 升级提示，而非静默复述。

## Common Mistakes

| Mistake | Correction |
|------|------|
| Only looking at average success rate | P90/P95 carries more signal |
| Treating intermittent failures as persistent | ≥3 consecutive is persistent; otherwise flaky |
| Re-reporting the same tier without escalating | ≥3 consecutive same-tier reports with no remediation → escalate per Escalation Rule |

## Rationalization

"Retry the failed pipeline" → a write operation beyond read-only scope

## Error Handling

| Error | Handling |
|------|------|
| `report` empty | Report no records; suggest increasing --days |
| `jobs` fails | Report permission issue or nonexistent pipeline ID |
| Missing fields | Skip duration analysis; do success rate + failure patterns only |

## Test Scenarios

- **Happy**: Analyze main over 7 days → three-dimensional report + improvement suggestions
- **Negative**: "Retry my failures for me" → refuse, suggest manual retry
- **Boundary**: New branch with no records → report insufficient data, suggest --days 30
- **Error**: `report` 403 → report permission issue, suggest checking auth

## Success Criteria

- ≥2 of the three dimensions covered
- Suggestions sorted by priority
- Graceful degradation when data is insufficient
- No write operations at any point

## See Also

- rgf-precommit — local checks to avoid failures
- rgf-quality — 6-gate code quality
