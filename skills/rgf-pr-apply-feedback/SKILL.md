---
name: rgf-pr-apply-feedback
description: |
  Use when the user asks to apply, address, or resolve PR review feedback, inline comments, or change requests.
  当用户要求应用、处理或解决 PR 审查反馈、行内评论或修改请求时使用。
---

# rgf-pr-apply-feedback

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
## Overview

Fetch pending review feedback · prioritize (security → logic → boundary → naming → style) · apply per-comment fix after user confirmation · mark resolved · push + notify reviewer · bounce back to `rgf-pr-review` for re-assessment until findings clear or the 3-round cap is hit. Does not perform the initial review or merge.

## When to Use

| Trigger | 中文 | Redirect |
|---------|------|----------|
| apply / address / resolve feedback | 应用/处理审查反馈 | — |
| resolve comments | 解决评论 | — |
| apply / pick up review | 审查后续 | — |
| review PR initially | 初次审查 | → `rgf-pr-review` |
| inline diff review | 行内审查 | → `rgf-pr-inline-review` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Performing initial PR code review | This skill applies existing feedback, not generates new reviews | `/rgf-pr-review` for initial 6-dimension code review |
| Creating a Pull Request | This skill operates on existing PRs with pending feedback | `/rgf-pr-create` for PR creation workflow |
| Merging or closing PRs | This skill applies feedback and resolves comments, not lifecycle ops | `/rgf-pr` for merge/close/reopen operations |
| Leaving inline review comments | This skill resolves existing comments, not creates new ones | `/rgf-pr-inline-review` for line-level review comments |
| Rejecting or disputing reviewer feedback | This skill applies feedback with user confirmation, not debates it | Discuss with reviewer directly before applying |
| Running quality checks after fixes | This skill focuses on applying feedback per-comment | `/rgf-quality` for full 6-gate quality verification |

## Core Pattern

```bash
rgf pr view <pr> --output json
```

1. Open the returned `data.url` on the hosting platform. Read review discussions and verdicts on that PR, including all pages and collapsed/outdated threads. Record each thread identifier or link, path, line, body and actual resolution state. Inspect overall change requests separately. PR metadata alone cannot establish that the queue is empty. On a read error or unavailable discussion UI, give the PR URL and report the queue as unknown.
2. Read the source repository, branch and current commit from the PR page. Cross-check `data.headBranch` and `data.headSha` where returned. Match both fetch and push URLs of the local source remote to the verified source repository (`git remote get-url <remote>` and `git remote get-url --push <remote>`). A fork can have the same branch name as the base repository. Fetch that source branch and compare its full commit ID with the PR head. Prepare a clean task worktree at the verified commit.
3. For each confirmed finding, edit, test and commit in that worktree. Confirm the intended push, re-check the source repository, branch and head, then push fast-forward to that same remote and branch (`git push <source-remote> HEAD:refs/heads/<source-branch>`). If the source moved, fetch and re-evaluate. If the fork is unavailable or read-only, retain the local commits and report what is needed to deliver them.
4. Verify the new head on the PR page. Resolve each addressed thread via its platform discussion control and read back its resolved state. Record still-open or unresolvable threads. Send the authorized summary on the base PR with `rgf pr comment <pr> --body "<summary>"` from the base repository context.
5. Inspect the diff since the last round. Comments/docs-only changes may skip another code review. For logic changes, run `rgf-pr-review` and use its observed verdict. Preserve user-deferred findings across rounds. After three rounds, report remaining findings and hand the decision to the user.

## Responsibility

**In:** prioritize · apply fixes (confirmed) · test · resolve · push (confirmed) · notify · bounce back to `rgf-pr-review` · escalate to user at round cap.
**Out:** initial review · inline review · approve/merge.

### 🚫 Do Not

- ❌ Push without confirmation
- ❌ Resolve without passing tests
- ❌ Auto-accept all comments (user confirms each)

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Comment is clear, just apply" | Every change needs user confirmation |
| "Small change, always OK" | Size never waives confirmation |
| "Reviewer rushing my PR" | Urgency ≠ skip verification |
| "Tests passed, resolve now" | User confirms per comment |

## Red Flags

- 🚩 "Apply all feedback" — confirm each comment
- 🚩 "Skip tests, resolve immediately" — tests must pass
- 🚩 "Push right now" — show summary; wait for explicit approval
- 🚩 Architectural change — discuss first, no auto-modify
- 🚩 PR branch unknown — confirm before `git checkout`

## Error Handling

| Error | Recovery |
|-------|----------|
| `pr view` — PR not found | Stop; report invalid PR number |
| Branch already on `pr-branch` | Fetch latest; confirm no uncommitted local work |
| Edit produces test failure | Do not commit; do not resolve; ask user to proceed or abort |
| Resolution fails or is unavailable | Keep the thread pending and provide its PR discussion link. |
| Push rejected | Refresh the verified source branch and compare heads before retrying. |
| User rejects a comment | Skip; record as "rejected — user decision" |
| Ambiguous reviewer location (no line) | Ask user to disambiguate or skip |
| `rgf-pr-review` bounce-back fails (API/auth/network error) | Stop the loop; report the error; do not assume approve or request-changes; leave `branch` as-is for manual re-run |
| Test exit code captured after `\|\| true` (e.g. `wait ... \|\| true; EXIT=$?`) | `EXIT` is always 0 — capture immediately after the command, never after a `\|\| true` guard |

## Test Scenarios

### 1: Happy Path
- **Given** 3 pending comments · **When** "apply feedback" · **Then** Apply each (confirmed), test, commit, push to the confirmed source, verify the PR head, resolve, notify

### 2: Negative
- **Given** "review PR" · **Then** → `rgf-pr-review`

### 3: Boundary
- **Given** applied locally · **When** Claude tries push without confirmation · **Then** Violation — must show and wait

### 4: Error
- **Given** edit fails test · **Then** No commit/resolve; continue to next

### 5: Loop Continues
- **Given** post-push `rgf-pr-review` returns `request-changes` with 2 unresolved findings · **When** round < 3 · **Then** filter session-rejected findings, re-confirm remaining with user, loop back to fix step

### 6: Rejected Finding Not Repeated
- **Given** user rejected a finding at `path:line` in round 1 · **When** round 2 re-review flags the same `path:line` again · **Then** filtered out silently, not re-shown to user

### 7: Comment-Only Diff Short-Circuits
- **Given** round's diff content is entirely comment/doc changes (no logic lines changed, verified by reading the diff, not just `git diff --stat`) · **When** push completes · **Then** skip `rgf-pr-review` bounce-back entirely, go straight to DONE

### 8: Round Cap Escalation
- **Given** round 3 push completes and `rgf-pr-review` still returns `request-changes` with actionable findings · **When** loop would continue · **Then** stop automatic looping, show remaining findings + round count, hand decision back to user

## Success Criteria

- [ ] Each modification confirmed before commit
- [ ] Tests pass before resolve
- [ ] Push only after user confirmation
- [ ] Reviewer notified via `rgf pr comment <pr>`
- [ ] No out-of-scope commands
- [ ] Loop terminates on findings reaching zero, not on comment list exhaustion
- [ ] Round cap is 3; reaching it with findings still open escalates to the user instead of retrying silently
- [ ] Test exit codes are captured immediately after the command, never after `|| true`

## Common Mistakes

- ❌ **Pushing without confirmation** — always show draft and await user OK.
- ❌ **Merging after applying feedback** — merging is a separate skill.

## See Also

- `rgf-pr-review` — initial code review
- `rgf-pr-inline-review` — inline per-line review
- `rgf-pr` — PR lifecycle
- `rgf-commit` — commit conventions
- `rgf-precommit` — pre-commit gates before push
- `rgf-quality` — post-fix quality verify

## Trigger Keywords

| English | 中文 |
|---------|------|
| apply feedback, address feedback | 应用反馈, 处理反馈 |
| resolve comments, pick up comments | 解决评论, 处理评论 |
| review follow-up, review changes | 审查后续, 审查修改 |
