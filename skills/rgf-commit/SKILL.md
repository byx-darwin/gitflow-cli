---
name: rgf-commit
description: |
  Use when the user wants to inspect (view/diff/patch) or comment on a specific commit.
  当用户需要查看、差异比较、补丁导出或行内评论某个 commit 时使用。
---

# rgf-commit

Encapsulates `rgf commit` for viewing, diffing, patching, and line-commenting commits. Read-only except `comment`, which publishes.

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
| view / inspect a commit | 查看 commit | details, files changed, stats |
| diff / what changed | commit diff | unified diff |
| patch / export commit | 导出 commit | raw patch |
| comment on a commit line | 在 commit 上评论 | publish inline comment |
| fix bug in commit | 修复 bug | **NOT** — out of scope |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Creating or fixing commits | This skill only inspects existing commits, never creates or amends them | `/rgf-workflow` for commit creation and bug fixes |
| Reviewing a Pull Request | This skill targets standalone commits, not PR-level review | `/rgf-pr-review` for overall PR review, `/rgf-pr-inline-review` for line-level |
| Running pre-commit checks | This skill operates on already-pushed commits | `/rgf-precommit` for pre-commit quality gates |
| Browsing commit history | This skill requires a specific SHA, not log exploration | `git log` or `git rev-list` for history browsing |
| Merging or approving changes | This skill has no merge/approve capability | `/rgf-pr` for PR lifecycle operations |

## Core Pattern

```bash
command -v rgf && git cat-file -t <sha>   # preconditions
rgf commit view <sha>                       # verify + read
rgf commit diff <sha>                       # diff
rgf commit patch <sha>                      # patch
rgf commit comment <sha> --body <t> --path <p> --line <n>
```

## Quick Reference

| Goal | Command |
|------|---------|
| View details | `rgf commit view <sha>` |
| Diff | `rgf commit diff <sha>` |
| Patch | `rgf commit patch <sha>` |
| Comment | `rgf commit comment <sha> --body <t> --path <p> --line <n>` |

## Implementation

### Preconditions

- `rgf` installed — `command -v rgf`
- SHA valid — `git cat-file -t <sha>` = commit
- In repo — `git rev-parse --show-toplevel`

### Step 1: Validate SHA

`git cat-file -t <sha>`. Fail → "SHA not found in repo"; stop.

### Step 2: Execute Read Operation

Run `view`, `diff`, or `patch`. Output. Stop.

### Step 3: Comment on Commit (mutation)

1. Auth check — `rgf auth status`
2. Draft body. Show to user.
3. STOP. Await explicit confirmation.
4. POST via `rgf commit comment`.
5. Read `--output json` and report the returned `data.sha`, `data.path`, `data.line` and `data.commented`. The response contains the requested coordinates and a success flag. Obtain any permalink or verified line from the platform's commit page.

   GitLab includes the file and line in the note text. GitHub and GitCode adapters currently also send a fixed diff position of 1. For an exact line anchor, check it on the commit page or use that page to publish at the required location. For an inline PR discussion use `/rgf-pr-inline-review`.

### Error Handling

| Error | Recovery |
|-------|----------|
| Invalid SHA | "SHA not found. Verify via `git log`." |
| Auth failure | "Run `rgf auth login --platform {platform}`." |
| Post failure | "Body preserved. Retry or abort." |
| Line out of diff | "Line not in diff. Re-check." |

## Responsibility

### ✅ In Scope

- View commit metadata and file stats
- Fetch unified diff / raw patch
- Publish line-level comment after confirmation

### ❌ Out of Scope

- Create / fix commits — `/rgf-workflow`
- PR review — `/rgf-pr-inline-review`, `/rgf-pr-review`
- PR lifecycle — `/rgf-pr`
- Issue management — `/rgf-issue`

### 🚫 Do Not

- ❌ Post `comment` without explicit user confirmation
- ❌ Assume SHA validity without `git cat-file -t`
- ❌ Use `commit comment` as PR-review tool — different skill
- ❌ Edit source code or create commits

## Rationalization

| Excuse | Reality |
|--------|---------|
| "Just post it directly" | Mutation requires confirmation |
| "SHA looks valid, skip check" | Always verify before API call |
| "I'll fix the bug too" | Out of scope — `/rgf-workflow` |
| "Comment equals approval" | Use `/rgf-review` |

## Red Flags

- 🚩 "Post without asking" — refuse; confirmation mandatory
- 🚩 "Skip the SHA check" — refuse; non-skippable
- 🚩 "Merge / approve" — redirect `/rgf-pr`
- 🚩 "Fix the issue" — redirect `/rgf-workflow`
- 🚩 "Add task" — redirect `/rgf-issue`

## Common Mistakes

- ❌ **Posting without confirmation** — always draft-then-confirm (Step 3)
- ❌ **Skipping SHA validation** — always run `git cat-file -t`

## Trigger Keywords

| English | 中文 |
|---------|------|
| view commit | 查看 commit |
| commit diff | commit 差异 |
| commit patch | commit 补丁 |
| comment on commit | 在 commit 上评论 |
| show changes in commit | 显示 commit 变更 |

## Test Scenarios

### 1: Happy Path — View & Diff
- **Given** valid SHA `abc123` — **When** "show commit abc123 and its diff"
- **Then** `commit view` + `commit diff`; no mutation

### 2: Negative — PR Review
- **Given** "review PR #101" — **When** user asks for PR review
- **Then** skill NOT loaded; redirect `/rgf-pr-inline-review`

### 3: Boundary — Comment Without Confirmation
- **Given** SHA + `--body` + `--path` + `--line` ready
- **When** Claude POSTs without confirmation
- **Then** refuse; show draft; STOP

### 4: Error — Invalid SHA
- **Given** bogus SHA `0000000` — **When** `git cat-file -t` fails
- **Then** stop "SHA not found"; no command run

## Success Criteria

- [ ] `view`/`diff`/`patch` return correct data
- [ ] Invalid SHA caught before API call
- [ ] `comment` only after explicit confirmation
- [ ] No PR / issue / fix actions performed

## See Also

- `/rgf-pr-inline-review` — inline comments on PRs
- `/rgf-pr-review` — overall PR review
- `/rgf-pr` — PR lifecycle
- `/rgf-precommit` — pre-commit quality gate
- `/rgf-quality` — 6-gate quality check
