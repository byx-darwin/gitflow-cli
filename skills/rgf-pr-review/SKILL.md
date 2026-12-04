---
name: rgf-pr-review
description: |
  Use when the user requests an overall code review of a Pull Request
  and needs to submit a verdict via rgf.
  当要求对 PR 进行整体代码审查并提交审查结论时使用。
---

# rgf-pr-review

6-dimension PR diff assessment + overall verdict via `rgf review`. Line-level comments → `rgf-pr-inline-review`.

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
| review PR | 审查 PR | overall verdict |
| approve / LGTM | 审批 / 通过 | post-analysis |
| request changes | 要求修改 | PR blocked |
| inline / line review | 逐行评论 | → `rgf-pr-inline-review` |
| merge / close | 合并/关闭 | → `rgf-pr` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Leaving line-level inline comments | This skill submits an overall verdict, not per-line comments | `/rgf-pr-inline-review` for line-level inline review |
| Applying review fixes to code | This skill assesses code and submits verdict, not modifies source | `/rgf-pr-apply-feedback` for applying fixes |
| Merging or closing the PR | This skill submits review verdicts, not lifecycle operations | `/rgf-pr` for merge/close/reopen |
| Creating a Pull Request | This skill reviews existing PRs only | `/rgf-pr-create` for PR creation workflow |
| Deep security vulnerability scanning | This skill includes security as one of 6 dimensions, not a full audit | `/rgf-security-check` for comprehensive security audit |
| Submitting verdict without reading diff | This skill requires full diff analysis before verdict | Non-negotiable — always read diff first |

## Evidence Grading

| Tier | Meaning | Hard rule |
|---|---|---|
| `Measured` | Command run this session | No output → downgrade to `Inferred`. |
| `Inferred` | Read from code/config/diff | Must cite `path:line`. |
| `Unverified` | Not verified this run | Must state why; never omitted. |

Reused verbatim from `rgf-walkthrough`/`rgf-smell`/`rgf-quality`. Every
dimension verdict in Step 2/3 carries one of these three tiers.

## Core Pattern

```bash
rgf pr view <n>              # 1. verify
rgf pr diff <n>                          # 2. diff
# 3. assess 6 dims; draft conclusion
rgf review approve <n> --body "<c>"      # 4. submit (or request-changes / comment)
```

## Quick Reference

| Goal | Command |
|------|---------|
| Approve | `rgf review approve <n> --body "<c>"` |
| Request changes | `rgf review request-changes <n> --body "<c>"` |
| Comment | `rgf review comment <n> --body "<c>"` |

Dimensions: correctness, security, performance, maintainability, test-coverage, documentation. Full items: [checklist](../../docs/references/pr-review-checklist.md).

## Implementation

### Preconditions

- Open PR — `rgf pr view <n>`

### Step 1: Fetch

`rgf pr view <n>` then `rgf pr diff <n>`. Confirm open, not draft/merged. Empty diff → stop.

### Optional semantic precheck (read-only)

For additional risk triage, prepare a reviewed JSON file with the PR title,
short description, explicit repository visibility, test status, and changed
file entries. See [PR precheck input](../../docs/pr-review-precheck.md) for the
schema. Review and redact the content before running:

```bash
rgf pr precheck --input /tmp/pr-precheck.json --live --output json
```

Live Jev use requires the `gitflow-jev` build feature,
`GF_DECISION_PROVIDER=jev`, and a TypeSafe key from `TYPESAFE_API_KEY` or the
macOS `ai.typesafe.api-key` Keychain item. Private or unknown
visibility also requires `--allow-private`. Without a provider, the command
returns deterministic facts with `status: unavailable`; continue Step 2.
The report separates facts from model inferences and unverified hypotheses.
Candidate source hunks are places to inspect in the full diff, not proof of a
defect. Never turn a precheck score into a verdict or skip the full review.

### Step 2: Assess 6 Dimensions

For each dimension (correctness, security, performance, maintainability, test-coverage, docs): ✅ or ⚠️ with `path:line`, plus an Evidence Tier — `Inferred` for a diff-reading judgment (the default; cites `path:line`), `Measured` when backed by a command actually run this session (command + output required), `Unverified` for an unresolved suspicion (state why, never omit). See [checklist](../../docs/references/pr-review-checklist.md).

### Step 3: Draft Conclusion

Per-dimension verdicts with `path:line` for ⚠️ items, carrying the same Evidence Tier assigned in Step 2 — never upgrade a tier between Step 2 and Step 3. See [checklist](../../docs/references/pr-review-checklist.md).

### Step 4: Submit

- All ✅ → `rgf review approve <n> --body "<conclusion>"`
- Any ⚠️ → `rgf review request-changes <n> --body "<conclusion>"`
- Comment only → `rgf review comment <n> --body "<conclusion>"`

Output PR URL.

### Error Handling

- `pr view` 404 → stop. Check PR number.
- Empty diff → stop. PR may be merged.
- Auth failure → run `rgf auth login`.
- `review` fails → surface error, stop.

## Responsibility

### ✅ In Scope

- Fetch PR metadata + diff
- 6-dimension assessment
- Conclusion with `path:line` citations
- Submit verdict via `rgf review`

### ❌ Out of Scope

- Line-level inline comments → `rgf-pr-inline-review`
- Applying fixes → `rgf-pr-apply-feedback`
- PR lifecycle → `rgf-pr`
- Deep security scanning → `rgf-security-check`

### 🚫 Do Not

- ❌ Verdict before reading diff
- ❌ Publish `[logic]`/`[security]` inline comments — that is `rgf-pr-inline-review`
- ❌ Edit source or run `cargo fix` from findings
- ❌ Merge / close after approve
- ❌ Skip security — even for small changes

## 🔁 Delegation

| User Intent | Delegate To |
|-------------|-------------|
| Inline review | `/rgf-pr-inline-review` |
| Apply feedback | `/rgf-pr-apply-feedback` |
| Merge / close | `/rgf-pr` |

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Small change, skip" | One-liners can hide vulnerabilities. |
| "Inline faster" | Inline is `rgf-pr-inline-review`'s job. |
| "读了 diff 就是 Measured" | 读 diff 得出的判断是 `Inferred`；`Measured` 需要实际跑过验证命令并有输出 |

## Red Flags

- 🚩 "approve without reviewing" — Refuse. Read diff.
- 🚩 "leave line comments" — → `rgf-pr-inline-review`.
- 🚩 "fix the issues" — → `rgf-pr-apply-feedback`.
- 🚩 "结论没写证据等级" — Refuse. 每条 ✅/⚠️ 判断都要标 `Measured`/`Inferred`/`Unverified`

## Test Scenarios

### 1: Happy Path

- **Given** PR #101 open
- **When** "review #101"
- **Then** Fetches diff, approves #101, outputs URL

### 2: Negative — Inline Comments

- **Given** Wants line-level
- **When** "Leave inline comments on #101"
- **Then** NOT loaded. → `rgf-pr-inline-review`.

### 3: Boundary — Apply Fixes

- **Given** User asks to fix findings
- **When** "review #101 and fix"
- **Then** Submits request-changes. No edits. → `rgf-pr-apply-feedback`.

### 4: Error — PR Not Found

- **Given** PR #99999 doesn't exist
- **When** "review #99999"
- **Then** `pr view` 404. No fabricated verdict.

## Success Criteria

- [ ] Verdict submitted with PR URL
- [ ] All 6 dimensions assessed; ⚠️ cite `path:line`
- [ ] Security evaluated
- [ ] No inline comments / fix / merge

## Common Mistakes

- ❌ **Approving without reading diff** — violates Preconditions. Read diff first.
- ❌ **Publishing inline comments** — line-level belongs to `rgf-pr-inline-review`.
- ❌ **把 diff 阅读判断标成 Measured** — 未实际执行验证命令的判断只能是 `Inferred`

## Trigger Keywords

| English | 中文 |
|---------|------|
| review PR, check pull request | 审查 PR |
| approve, LGTM | 审批、通过 |
| request changes, reject | 要求修改、驳回 |
| code review verdict | 代码审查结论 |
| overall PR review | 整体审查 PR |

## See Also

- `rgf-pr-create` — create a PR
- `rgf-pr-inline-review` — line-level inline comments
- `rgf-pr-apply-feedback` — applies feedback as code changes
- `rgf-pr` — PR lifecycle
