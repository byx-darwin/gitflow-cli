---
name: rgf-regression
description: |
  Use when the user runs smoke/regression tests against the gitflow CLI, needs to parse test results for regressions, or wants classified failures surfaced for manual bug filing.
  当用户运行冒烟/回归测试、解析测试结果或需要将失败分类整理以便手动提交 Issue 时使用。
---

# rgf-regression

Runs `scripts/smoke-test.sh`, parses PASS/FAIL/SKIP, classifies real failures and surfaces them for the user to file manually via `rgf issue create`. Defaults to `--read-only`. In the default mode the script checks help and attempts read APIs. With `--write` it adds help checks for write commands and skips the live read probes. Neither mode exercises remote writes. It does not fix bugs or edit scripts.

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

Use this skill when you need to verify that the `rgf` CLI is working correctly
after changes, before release, or when debugging CLI-related issues.

### Specific Scenarios

| # | Scenario | Trigger Phrase | Expected Action |
|---|----------|----------------|-----------------|
| 1 | Post-change verification | "verify my changes didn't break rgf" | Run read-only smoke test, report PASS/FAIL |
| 2 | Pre-release gate | "run pre-release checks" | Run smoke test as part of release preparation |
| 3 | Debugging CLI issues | "rgf commands are failing" | Run smoke test to identify which operations fail |
| 4 | Quick health check | "is rgf working?" | Run minimal smoke test, report status |
| 5 | Regression detection | "check for regressions" | Run full smoke test, compare with baseline |

### Language-Specific Triggers

| English | 中文 | Context |
|---------|------|---------|
| smoke test | 冒烟测试 | Quick CLI health check |
| regression test | 回归测试 | Post-change verification |
| pre-release check | 发版前检查 | Before publishing release |
| verify CLI | 验证 CLI | Confirm CLI functionality |
| rgf is broken | rgf 坏了 | Debug CLI failures |

## When NOT to Use

Do NOT use this skill in the following scenarios:

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Fixing a bug | This skill only detects and reports bugs, doesn't fix them | `/rgf-workflow` for bug fixes |
| Code review | This skill runs tests, doesn't review code | `/rgf-pr-review` for code review |
| Full quality gate | This skill only runs smoke tests, not full CI | `/rgf-quality` for complete quality checks |
| Testing other projects | This skill is designed for `rgf` CLI only | Use project-specific test commands |
| CI pipeline | Smoke tests with manual Issue filing shouldn't run in CI | Use `scripts/smoke-test.sh` directly with exit code |
| Performance testing | This skill checks functionality, not performance | Use benchmarking tools |

### Common Misconceptions

| Misconception | Reality |
|---------------|---------|
| "This will fix the bug" | No — it only reports classified failures; the user files the Issue with `rgf issue create` |
| "This replaces CI" | No — it's a quick local check, not a CI replacement |
| "This works for any project" | No — it's hardcoded to `scripts/smoke-test.sh` |

## Core Pattern

### Optional semantic oracle (Issue #389)

After the existing deterministic smoke/contract assertions, a reviewed,
versioned capture suite can be evaluated with
`rgf regression semantic-eval --suite <suite.json> --responses <saved.json>`.
The suite must record the actual exit-code, schema, and side-effect assertion
results for each case. The CLI skips Jev for factual failures and exits nonzero
for them; semantic findings remain advisory. `--live` is an explicit opt-in,
with at most four concurrent requests and a 50-case limit. Without it, ordinary
CI needs no Jev key. Never treat a semantic finding as a release verdict or file
an Issue automatically. See [semantic-regression](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/semantic-regression.md).

```bash
test -f scripts/smoke-test.sh
bash scripts/smoke-test.sh --platform github 2>&1
# parse EXIT + PASS/FAIL/SKIP
# FAIL>0 → classify → surface summary → prompt manual `rgf issue create`
```

## Quick Reference

| Goal | Command |
|------|---------|
| Read-only | `bash scripts/smoke-test.sh --platform github` |
| Verbose | `bash scripts/smoke-test.sh --platform github --verbose` |
| Write-command help | `bash scripts/smoke-test.sh --platform github --write` |

Platforms: github, gitlab, gitcode. Default mode: read-only; `--write` requires explicit user confirmation.

## Report Output & Archiving

When invoked as the Phase 3 change-surface gate step of `rgf-workflow`
(Issue #344), the audit-trail report goes to
`docs/regression-report-<issue-number>-<YYYY-MM-DD>.md`. Once
`regression-report-*.md` files under `docs/` exceed 5, move all but the 5
most recent (ordered by the issue number embedded in the filename) into
`docs/reports-archive/<YYYY>-Q<N>/`, bucketed by each report's own date. See
`docs/index.md` → Reports Archive for the full policy.

## Flowchart

```mermaid
flowchart TD
    START[Run smoke test] --> MODE{Mode?}
    MODE -->|read-only default| EXEC[bash smoke-test.sh]
    MODE -->|user passes --write| CONF{include write-command help?}
    CONF -->|yes| WRITE[check write-command help]
    CONF -->|no| STOP[abort]
    EXEC --> RESULT{Exit code?}
    RESULT -->|0 pass| DONE[report checks exercised and skipped]
    RESULT -->|non-zero| CLASS{classify failure}
    CLASS --> REPAIR[surface summary, prompt manual rgf issue create]
    WRITE --> EXEC
```

## Implementation

### Preconditions

- In git repo — `git rev-parse --show-toplevel`
- `scripts/smoke-test.sh` executable
- `rgf` on PATH — `command -v rgf`
- Auth valid for live API reads; report skipped checks on auth failure

### Steps

1. **Parameters** — platform default `github`; `--write` only on explicit user request.
2. **Run** — `bash scripts/smoke-test.sh --platform <p> [--write] [--verbose]`; capture output + exit code.
3. **Parse** — extract `PASS_COUNT`, `FAIL_COUNT`, `SKIP_COUNT`. Exit 0 → report which API probes passed or were skipped and which commands only exercised help. Else Step 4.
4. **Classify** — per `[FAIL]` line: `command not found` / `auth` (🔴 critical, skip report); `4xx`/`5xx` / `timeout` (🟠); `mismatch` (🟡). Auth/network = transient → no report. Real bug → assemble a Markdown summary (error type, command, log excerpt) and prompt the user whether to file it manually via `rgf issue create`.
5. **Report** — render markdown summary table + per-failure detail + a suggested `rgf issue create` command for the user.

### Error Handling

| Error | Recovery |
|-------|----------|
| script missing | `chmod +x` or stop |
| auth/network fail | Stop. Advise `rgf auth login` |
| flaky | Re-run once; flag if persists |
| >5 failures | Single collective summary prompt |

## Responsibility

### ✅ In Scope

- Run script, parse output, classify, surface a Markdown summary, prompt manual `rgf issue create`

### ❌ Out of Scope

- Fixing bugs — this skill only reports, never fixes
- Editing `scripts/smoke-test.sh`
- Filing or closing Issues — the user runs `rgf issue create` manually

### 🚫 Do Not

- ❌ Run `--write` without explicit confirmation
- ❌ Report transient auth/network failures
- ❌ Auto-file Issues from CI pipelines
- ❌ Duplicate-report known flaky failures

## 🔁 Delegation

| Intent | Delegate To |
|--------|-------------|
| Run smoke test | This skill |
| File bug | `/rgf-issue-create` (manual, user-confirmed) |
| Fix root cause | `/rgf-workflow` |
| Pre-release gate | `/rgf-release` |

## Rationalization

| Excuse | Reality |
|--------|---------|
| "Just a smoke test" | Write-command help exercises CLI parsing only |
| "Auth later" | Auth-less runs yield false failures |

## Red Flags

- 🚩 "Run write mode" — Identify this as a help-only run
- 🚩 "Ignore auth" — Refuse. Auth-fix first
- 🚩 "Report every failure" — Suppress transient
- 🚩 CI + auto-filing — Refuse; CI uses exit code only

## Trigger System

This skill is triggered when the user's intent matches these scenarios:

### Primary Triggers (High Confidence)

| EN Trigger | ZH Trigger | Context Required | Action |
|------------|------------|------------------|--------|
| `run smoke test` | `跑冒烟测试` | Testing rgf CLI | Execute smoke-test.sh |
| `check for regressions` | `检查回归` | Post-change verification | Execute smoke-test.sh |
| `verify rgf works` | `验证 rgf 是否正常` | CLI health check | Execute smoke-test.sh |
| `pre-release check` | `发版前检查` | Before release | Execute smoke-test.sh |

### Secondary Triggers (Medium Confidence)

| EN Trigger | ZH Trigger | Context Required | Action |
|------------|------------|------------------|--------|
| `rgf is broken` | `rgf 坏了` | CLI debugging | Diagnose + smoke test |
| `test failed after changes` | `改动后测试失败` | Post-change issue | Run regression check |

### Negative Triggers (Do NOT Load)

| Phrase | Likely Intent | Correct Skill |
|--------|---------------|---------------|
| `fix bug` | Bug fixing | `/rgf-workflow` |
| `review code` | Code review | `/rgf-pr-review` |
| `run tests` (for user's project) | Project testing | Project-specific commands |
| `quality check` | Full quality gate | `/rgf-quality` |

### Trigger Decision Tree

```
User says something about "test" or "check"
    │
    ├─ Is it about rgf CLI specifically?
    │   ├─ YES → Load rgf-regression
    │   └─ NO → Is it about code review?
    │       ├─ YES → Load rgf-pr-review
    │       └─ NO → Is it about full quality?
    │           ├─ YES → Load rgf-quality
    │           └─ NO → Ask for clarification
    │
    └─ Is it about fixing a bug?
        └─ YES → Load rgf-workflow
```

## Test Scenarios

### 1: Happy Path — git repo, script present, auth valid, "run smoke test" → read-only, EXIT=0, summary report, done.

### 2: Negative — "fix login bug" → NOT loaded. → `/rgf-workflow`.

### 3: Boundary — 3 auth-related failures → classified transient, not surfaced for filing, user advised `auth login`.

### 4: Error — `--write` → report help coverage; remote write behavior remains unverified.

### 5: Error — script missing → Stop.

## Usage Examples

### Example 1: Quick Health Check

**User**: "Is rgf working?"

**Action**:
```bash
bash scripts/smoke-test.sh --platform github
```

**Expected Output**:
```
=== Smoke Test Results ===
Platform: github
Mode: read-only

✅ PASS: auth status
✅ PASS: issue list
✅ PASS: pr list (API)

Summary: 3 passed, 0 failed, 0 skipped
```

---

### Example 2: Post-Change Verification

**User**: "I made some changes, verify nothing is broken"

**Action**:
```bash
bash scripts/smoke-test.sh --platform github --verbose
```

**Expected Output** (if failure):
```
=== Smoke Test Results ===
Platform: github
Mode: read-only

✅ PASS: auth status
❌ FAIL: issue list
   Error: 404 Not Found
✅ PASS: pr list (API)

Summary: 2 passed, 1 failed, 0 skipped

Classifying failures...
🟠 issue list: 4xx error (possible API change)

Summary ready. File this as an Issue manually?
  rgf issue create --title "issue list: 4xx error" --label bug
```

---

### Example 3: Pre-Release Check

**User**: "Run pre-release checks before publishing"

**Action**:
```bash
# Run smoke test first
bash scripts/smoke-test.sh --platform github
# Then run full quality gate (delegate to rgf-quality)
```

**Expected Workflow**:
1. Smoke test passes → proceed to release
2. Smoke test fails → stop, investigate failures

---

### Example 4: Debugging CLI Issues

**User**: "rgf commands are failing, what's wrong?"

**Action**:
1. Check auth: `rgf auth status`
2. If auth valid → run smoke test to identify which operations fail
3. Classify failures and report

---

## Quick Start

```bash
# 1. Verify prerequisites
test -f scripts/smoke-test.sh && echo "Script ready" || echo "Script missing"
command -v rgf && echo "rgf installed" || echo "rgf not found"
rgf auth status # Check data.loggedIn for the selected platform

# 2. Run smoke test
bash scripts/smoke-test.sh --platform github

# 3. Check results
# Exit code 0 = zero recorded failures; report skipped probes
# Exit code non-zero = failures detected (see report)
```

## Success Criteria

- [ ] Report API reads and help-only checks separately
- [ ] PASS/FAIL/SKIP parsed and reported
- [ ] Transient failures filtered
- [ ] Real bugs surfaced with a summary and a prompt for manual `rgf issue create`
- [ ] Markdown report rendered

## Common Mistakes

- ❌ **Defaulting to write mode** — read-only is default
- ❌ **Reporting auth failures** — `auth status` first
- ❌ **Ignoring non-zero exit** — always triggers Step 4

## See Also

- `rgf-issue-create` — manual bug filing
- `rgf-release` — pre-release gate
- `rgf-quality` — quality checks
- `rgf-pipeline-analyzer` — CI inspection
