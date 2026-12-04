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
rgf pr view <pr>                               # fetch + list pending
# prioritize → confirm each comment with user
git checkout <pr-branch>                                       # confirmed PR branch
# per comment: edit → test → commit (referencing reviewer + location)
# Note: resolve comments via platform web UI (GitHub/GitLab)
git push origin <pr-branch>                                    # ONLY after explicit confirmation
rgf pr comment <pr> --body "<summary>"                 # notify

# Round loop: round starts at 1 on the first push above, caps at 3
DIFF=$(git diff <last-round-sha>..HEAD)
# inspect DIFF content (not just --stat): only comment/doc lines changed, no logic lines?
if [[ "$DIFF" touches only comment lines or doc/markdown files ]]; then
  : # short-circuit — no re-review, DONE
else
  rgf pr view <pr>                             # re-fetch verdict via rgf-pr-review
  # rgf-pr-review assesses 6 dimensions, submits via `rgf review approve|request-changes <n>`
  # request-changes findings are filtered against this session's in-memory rejected list
  # (dimension + path:line fingerprint) before being re-confirmed with the user
  # these findings carry no PR comment-id (they come from a review verdict, not a thread) —
  # fix and commit them without a resolve-comment call; see Flowchart node J
  # if round == 3 and actionable findings remain: escalate to user, stop looping
fi
```

## Preconditions

```bash
git rev-parse --is-inside-work-tree    # inside git repo
command -v rgf                  # CLI available
rgf auth status                 # authenticated
git rev-parse --abbrev-ref HEAD == <pr-branch>
```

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
| `resolve-comment` fails | Log failure; continue to next comment; report at end |
| `git push` conflict | Stop; print conflict files; ask user to resolve |
| User rejects a comment | Skip; record as "rejected — user decision" |
| Ambiguous reviewer location (no line) | Ask user to disambiguate or skip |
| `rgf-pr-review` bounce-back fails (API/auth/network error) | Stop the loop; report the error; do not assume approve or request-changes; leave `branch` as-is for manual re-run |
| Test exit code captured after `\|\| true` (e.g. `wait ... \|\| true; EXIT=$?`) | `EXIT` is always 0 — capture immediately after the command, never after a `\|\| true` guard |

## Flowchart

```mermaid
flowchart TD
  A[Start] --> B{rgf pr view <pr>}
  B -->|not found| STOP[Stop]
  B -->|found| C{Unresolved comments?}
  C -->|none| DONE[Done]
  C -->|yes| D[Prioritize sec→logic→bdry→naming→style]
  D --> E{User confirms comment?}
  E -->|reject/defer| NEXT[Next comment]
  E -->|fix| F[Checkout branch + edit]
  F --> G{Tests pass?}
  G -->|fail| H[Show output, no commit, no resolve]
  G -->|pass| I[Commit referencing reviewer + location]
  I --> J{Finding has a PR comment-id?}
  J -->|yes| J1[pr resolve-comment <pr> --comment-id <id>]
  J -->|no, from rgf-pr-review verdict| J2[No resolve call — cleared by next round's re-review]
  J1 --> NEXT
  J2 --> NEXT
  NEXT --> K{More comments?}
  K -->|yes| E
  K -->|no| L{Push confirmed by user?}
  L -->|no| DONE
  L -->|yes| M[git push + pr comment summary]
  M --> N{Diff since last round: comment/docs only?}
  N -->|yes| DONE
  N -->|no| O[Bounce back: rgf-pr-review]
  O --> P{Verdict: approve?}
  P -->|yes| DONE
  P -->|no, request-changes| Q[Filter out session-rejected findings]
  Q --> R{Any actionable findings remain?}
  R -->|no| DONE
  R -->|yes| S{Round count == 3?}
  S -->|no, increment round| E
  S -->|yes| T[Escalate: show remaining findings + round count, hand back to user]
  T --> END
  DONE --> END
```

## Test Scenarios

### 1: Happy Path
- **Given** 3 pending comments · **When** "apply feedback" · **Then** Apply each (confirmed), test, commit, resolve, push (confirmed), notify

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
