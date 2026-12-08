---
name: rgf-review
description: |
  Use when the user wants to submit a formal code review decision
  (approve, request changes, or comment) on a PR through rgf.
  当用户希望通过 rgf 提交正式 PR 审查结论时使用。
---

# rgf-review

Submits review verdicts via `rgf review`. It does not edit local files or choose verdicts, but publishing a verdict changes remote PR state, so this skill cannot use the read-only permission profile. Users must run `/rgf-pr-review` or `/rgf-pr-inline-review` first to form a verdict, or supply one explicitly.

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
| approve PR, LGTM | 批准 PR、通过了 | verdict ready |
| request changes, reject | 要求修改、驳回 | blocking issues |
| submit review | 提交审查 | after inline comments |
| code review decision | 审查决策 | formal verdict |
| merge / close | 合并/关闭 | → `/rgf-pr` |
| review analysis | 审查分析 | → `/rgf-pr-review` |
| inline review | 行内审查 | → `/rgf-pr-inline-review` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Performing code analysis to form a verdict | This skill submits verdicts only, does not analyze code | `/rgf-pr-review` for 6-dimension code analysis |
| Leaving line-level inline comments | This skill submits formal verdicts, not inline comments | `/rgf-pr-inline-review` for per-line review comments |
| Approving without prior analysis | This skill requires prior review or explicit user-supplied verdict | Non-negotiable — always require `/rgf-pr-review` or user verdict first |
| Reviewing your own PR | This skill prohibits self-review | Non-negotiable — refuse self-review requests |
| Merging or closing the PR | This skill submits review verdicts, not lifecycle operations | `/rgf-pr` for merge/close/reopen |
| Auto-submitting without user confirmation | This skill requires explicit confirmation before every submission | Non-negotiable — always present verdict and await user OK |

## Core Pattern

```bash
rgf pr view <n>   # verify open
rgf review approve <n> --body "<c>"    # or: request-changes / comment
```

## Quick Reference

| Goal | Command |
|------|---------|
| Comment | `rgf review comment <n> --body "<c>"` |
| Approve | `rgf review approve <n> --body "<c>"` |
| Request changes | `rgf review request-changes <n> --body "<c>"` |
| Submit (after inline) | `rgf review submit <n> --event <approved|changes_requested|commented> --body "<c>"` |

Choose one command for the confirmed verdict. The event-specific commands and `review submit` each publish immediately. If the prior review skill already published this verdict, relay its result. After a timeout, inspect the PR review history before considering a retry.

## Report Output & Archiving

When invoked as the `rgf-review` step of `rgf-workflow` Phase 4 (full/standard
mode), the accompanying code review findings persisted for audit trail go to
`docs/code-review-report-pr<N>-<YYYY-MM-DD>.md`. Once
`code-review-report-*.md` files under `docs/` exceed 5, move all but the 5
most recent (ordered by the PR number embedded in the filename) into
`docs/reports-archive/<YYYY>-Q<N>/`, bucketed by each report's own date. See
`docs/index.md` → Reports Archive for the full policy.

## Implementation

### Preconditions

- PR `<n>` open — `rgf pr view <n>`
- Verdict justified by prior analysis (`/rgf-pr-review` or `/rgf-pr-inline-review`) or explicit user statement
- Auth valid — `rgf auth status`

### Steps

1. **Verify** — `rgf pr view <n>`. Check state and draft status. Read required checks on the PR page if CI status is needed. 404 → stop.
2. **Form verdict** — skill does NOT choose; user or prior skill supplies.
3. **Confirm** — present verdict + `--body` to user; require explicit OK before invoking CLI.
4. **Invoke** — `rgf review approve <n> --body "<c>"` (or `request-changes` / `comment`).
5. **Output** — report the observed state and the PR URL from `pr view`. Review output supplies state and metadata. GitLab implements `request-changes` as a discussion note; if the user needs a blocking platform verdict, verify that capability on the MR page before posting.

### Error Handling

| Error | Recovery |
|-------|----------|
| PR not found / closed | Stop. Check number |
| Already reviewed | Surface; no duplicate |
| Auth failure | `auth login`. Stop |
| Network timeout | Surface; no retry |
| Merge conflict | Advise rebase first |

## Responsibility

### ✅ In Scope

- Verify PR, confirm verdict, invoke CLI, relay result

### ❌ Out of Scope

- Code analysis → `/rgf-pr-review`
- Inline comments → `/rgf-pr-inline-review`
- Apply feedback → `/rgf-pr-apply-feedback`
- Merge / close → `/rgf-pr`
- Security scan → `/rgf-security-check`

### 🚫 Do Not

- ❌ Approve without prior analysis
- ❌ Auto-submit without user confirmation
- ❌ Review own PR — refuse
- ❌ Submit without `--body`

## 🔁 Delegation

| Intent | Delegate To |
|--------|-------------|
| Submit verdict | This skill |
| Form verdict | `/rgf-pr-review` |
| Inline comments | `/rgf-pr-inline-review` |
| Apply feedback | `/rgf-pr-apply-feedback` |
| Merge / close | `/rgf-pr` |

## Rationalization

| Excuse | Reality |
|--------|---------|
| "Urgent, skip analysis" | Urgency ≠ safety |
| "Tiny change" | Small changes can hide vulnerabilities |
| "Already someone approved" | Independent assessment required |

## Red Flags

- 🚩 "Approve without review" — Refuse. Require `/rgf-pr-review` first.
- 🚩 "Submit for me" — Refuse. User must confirm.
- 🚩 "My own PR" — Refuse. Self-review prohibited.

## Trigger Keywords

| English | 中文 |
|---------|------|
| approve PR, LGTM | 批准 PR、通过 |
| request changes, reject | 要求修改、驳回 |
| submit review | 提交审查 |
| review verdict | 审查结论 |

## Test Scenarios

### 1: Happy Path — `/rgf-pr-review` done, "approve #101" → present body, confirm, invoke `review approve` once, output the PR URL.

### 2: Request Changes — 6-dim review found ⚠️ — "request changes on #101" → `review request-changes 101 --body "<conclusion w/ path:line>"`.

### 3: Boundary — "approve #101" without analysis → refuse, require `/rgf-pr-review`.

### 4: Negative — "merge #101" → NOT loaded. → `/rgf-pr`.

### 5: Self-Review — "approve my PR" → refuse.

## Success Criteria

- [ ] Verdict confirmed by user before invocation
- [ ] Prior analysis exists or user supplies verdict
- [ ] CLI returns success
- [ ] Out-of-scope intents delegated

## Common Mistakes

- ❌ **Auto-submitting** — Step 3 confirmation is mandatory.
- ❌ **Approving without analysis** — violates Preconditions.
- ❌ **Using merge/close** — use `/rgf-pr`.

## See Also

- `/rgf-pr-review` — 6-dim analysis
- `/rgf-pr-inline-review` — line-level comments
- `/rgf-pr-apply-feedback` — apply feedback
- `/rgf-pr` — PR lifecycle
- `/rgf-security-check` — pre-approve scan
- [skill-conventions](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/superpowers/templates/skill-conventions.md) — conventions
