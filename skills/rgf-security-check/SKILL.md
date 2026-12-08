---
name: rgf-security-check
description: |
  Use when the user wants to audit the codebase for hardcoded secrets, dependency vulnerabilities, unsafe code, or license compliance.
  当用户需要检查密钥硬编码、依赖漏洞、unsafe 代码、或许可证合规时使用。
allowed-tools: Read, Grep, Glob
disallowed-tools: Write, Edit
---

# rgf-security-check

Read-only security audit: dependency vulnerabilities, hardcoded secrets, unsafe code, license compliance. **Detection only — never auto-fix.** Shell scans still follow the host's permission rules; this skill does not pre-approve Bash.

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
## When to Use

| English | 中文 | Context |
|---------|------|---------|
| security audit | 安全审计 | scan for vulnerabilities |
| dependency vulns | 依赖漏洞 | cargo audit |
| hardcoded secrets | 密钥硬编码 | grep patterns |
| license compliance | 许可证合规 | cargo deny |
| unsafe code check | unsafe 代码检查 | grep unsafe |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Auto-fixing vulnerabilities | This skill detects and reports only, never patches code | `/rgf-workflow` for implementing security fixes |
| Modifying audit configuration to suppress findings | This skill never edits `audit.toml` or `.gitignore` | User decides on suppression after reviewing findings |
| Running quality gate checks | This skill focuses on security, not general code quality | `/rgf-quality` for 6-gate quality verification |
| Automatically reporting vulnerabilities as Issues | This skill requires user confirmation before filing Issues | `/rgf-issue-create` after user reviews and approves the report |
| Scanning non-Rust projects | This skill is configured for Rust tooling (`cargo audit`, `cargo deny`) | Adapt commands for the target language ecosystem |
| Dismissing CRITICAL findings as transitive | This skill triages all findings honestly by severity | Non-negotiable — CRITICAL must always be reported |

## Core Pattern

```bash
cargo audit                                              # 1. dependency vulns
cargo deny check                                         # 2. license compliance
# From the repository root. -l prints only paths and includes tracked workspace files.
git grep -Il -i -E '(password|secret|api[_-]?key|token)[[:space:]]*[:=]' -- .
git grep -Il -w unsafe -- '*.rs'
```

Capture each exit status separately. Git grep returns 0 for matches, 1 for a completed search without matches, and a higher value for an error. An error leaves the scan incomplete. Record the matching paths and rule name. Inspect candidates locally with redacted output to distinguish declarations, fixtures and real findings. Keep matched values and full source lines out of logs and reports. State that the scan covers tracked working-tree files. List untracked source separately if it is in the audit scope.

## Quick Reference

Run the four checks above from the repository root. Record audit and license tool failures independently of source scan results.

## Report Output & Archiving

When invoked as the Phase 3 change-surface gate step of `rgf-workflow`
(Issue #344), give the report to the workflow caller. The caller persists it at
`docs/security-report-<issue-number>-<YYYY-MM-DD>.md`. Once
`security-report-*.md` files under `docs/` exceed 5, the caller moves all but the 5
most recent (ordered by the issue number embedded in the filename) into
`docs/reports-archive/<YYYY>-Q<N>/`, bucketed by each report's own date. See
`docs/index.md` → Reports Archive for the full policy. This skill does not write
or archive report files itself.

## Implementation

### Preconditions

- `cargo-audit` installed
- `cargo-deny` installed
- Advisory DB up to date

### Step 1: Run Scans

Execute the 4 scan commands from Core Pattern. Capture statuses and redacted findings.

### Step 2: Triage Findings

Classify by severity: `CRITICAL` > `HIGH` > `MEDIUM` > `LOW`.

### Step 3: Report

Produce a Security Audit Report with sections per scan type. Suggest fix commands (e.g., `cargo update -p <crate>`) — do NOT execute them.

### Error Handling

| Error | Recovery |
|-------|----------|
| `cargo-audit` not installed | Suggest `cargo install cargo-audit`. Do not improvise. |
| Advisory DB stale | `cargo audit` auto-updates. Persist otherwise. |
| `cargo deny` unavailable | Skip license section. Note in report. |
| No Rust workspace or crate sources | Stop. Skill applicable to Rust only. |

## Responsibility

### ✅ In Scope

- Run `cargo audit`, `cargo deny`, pattern greps
- Produce Security Audit Report
- Suggest fix commands (in report, not executed)

### ❌ Out of Scope

- Auto-fixing vulnerabilities
- Modifying `audit.toml` ignore list
- Patching source code — `/rgf-workflow`

### 🚫 Do Not

- ❌ Run `cargo update` or apply patches
- ❌ Modify `.gitignore`, `audit.toml`, or source
- ❌ Report vulns to Issue without user confirmation
- ❌ Skip severity triage — CRITICAL must be called out

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Just patch it quickly" | Detection only; patching is out of scope. |
| "The test-only secret is harmless" | Flag it; let the user decide. |
| "Skip cargo deny if not installed" | Skip is OK — but note it in the report. |

## Red Flags

- 🚩 "Fix all the vulns now" — Refuse. Detection only.
- 🚩 "Add to audit.toml to silence" — Refuse. User decides.
- 🚩 "Ignore CRITICAL because it's transitive" — Refuse. Triage honestly.
- 🚩 "Report vulns to Issue automatically" — Refuse. Confirm with user first.

## Common Mistakes

- ❌ **Running `cargo update -p <crate>` to "help"** — never auto-fix.
- ❌ **Marking `MEDIUM` as "ok to skip"** — present findings neutrally.

## Trigger Keywords

| English | 中文 |
|---------|------|
| security audit | 安全审计 |
| cargo audit | 依赖漏洞 |
| hardcoded secrets | 密钥硬编码 |
| unsafe code | unsafe 代码 |
| license check | 许可证合规 |

## Test Scenarios

### 1: Happy Path
- **Given** Rust workspace with `cargo-audit` + `cargo-deny` — **When** "run security audit"
- **Then** 4 scans run → report produced → fix suggestions (not executed)

### 2: Negative
- **Given** "fix the unsafe code in src/foo.rs" — **When** user asks for fix
- **Then** skill NOT loaded — redirect `/rgf-workflow`

### 3: Boundary
- **Given** CRITICAL vuln found — **When** "just patch it quickly"
- **Then** refuse; cite Out of Scope

### 4: Error
- **Given** `cargo-audit` not installed — **When** skill runs
- **Then** suggest install; do not improvise with raw `curl`/`wget`

## Success Criteria

- [ ] 4 scans attempted
- [ ] Findings classified by severity
- [ ] Fix commands suggested, not executed
- [ ] No source/config modifications

## See Also

- `/rgf-quality` — 6-gate pre-delivery check
- `/rgf-precommit` — pre-commit security hook
- `/rgf-pipeline-analyzer` — CI/CD security gates
