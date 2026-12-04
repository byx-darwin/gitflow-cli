---
name: rgf-pr-create
description: |
  Use when the user wants to open a Pull Request through rgf — feature, fix, or draft PR.
  当用户希望通过 rgf 创建 Pull Request（功能、修复或草稿 PR）时使用。
---

# rgf-pr-create

Validates branch state, collects title/description, invokes `rgf pr create`, returns the new PR URL. Does not review, approve, merge, or close PRs.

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
| create a PR | 创建 PR | feature/fix branch ready |
| submit for review | 提交供审查 | pushed, awaiting reviewer |
| draft PR | 草稿 PR | work-in-progress |
| merge request | 合并请求 | GitLab terminology |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Reviewing or approving a PR | This skill creates PRs, not reviews them | `/rgf-pr-review` for overall code review and verdict |
| Merging or closing a PR | This skill only creates PRs, not manages lifecycle | `/rgf-pr` for merge/close/reopen operations |
| Applying review feedback | This skill handles creation, not post-review fixes | `/rgf-pr-apply-feedback` for addressing reviewer comments |
| Creating from a protected branch | This skill validates and refuses protected branch creation | Rebase onto a feature branch first |
| Checking CI/CD pipeline status | This skill validates branch state, not pipeline health | `/rgf-pipeline-analyzer` for CI/CD analysis |

## Core Pattern

```bash
command -v rgf && rgf auth status
git rev-parse --is-inside-work-tree
git branch --show-current
git rev-parse --abbrev-ref '@{u}'
# Set base_remote and base to the confirmed target repository remote and branch.
git fetch "$base_remote" "refs/heads/$base"
git merge-base --is-ancestor FETCH_HEAD HEAD
rgf pr create --title "<title>" --body "<body>" --head <head> --base <base> [--draft]
```

## Quick Reference

| Goal | Command |
|------|---------|
| Create | `rgf pr create --title "<t>" --body "<b>" --head <head> --base <base> [--draft]` |
| Push upstream | `git push -u origin <branch>` |
| Rebase | `git rebase FETCH_HEAD` |

## Implementation

### Preconditions

- Git repo — `git rev-parse --is-inside-work-tree`
- CLI + auth — `command -v rgf` + `rgf auth status`

### Step 1: Branch — not protected, has upstream. Else stop.

### Step 2: Changes + Base — diff warns non-conformant commits; stale base → rebase, stop.

### Step 3: Collect title (conventional prefix) + body (Markdown template). Confirm command.

### Step 4: Invoke `rgf pr create`. Success → URL. Failure → Error Handling.

### Error Handling

| Error | Recovery |
|-------|----------|
| Protected branch | Refuse. Stop. |
| No upstream | `git push -u`. Stop. |
| Base outdated | Rebase. Stop. |
| Auth failure | `auth login`. Stop. |
| Network timeout | Surface. No retry alone. |

## Flowchart

```mermaid
flowchart TD
    A[Start] --> B{git repo?}
    B -->|no| S1[Stop]
    B -->|yes| C{protected?}
    C -->|yes| S2[Refuse]
    C -->|no| D{upstream?}
    D -->|no| S3[push -u]
    D -->|yes| E{base current?}
    E -->|no| S4[rebase]
    E -->|yes| F[collect]
    F --> G{confirm?}
    G -->|no| S5[Stop]
    G -->|yes| H[pr create]
    H --> I{success?}
    I -->|no| J[Error Handling]
    I -->|yes| K[URL]
```

## Responsibility

### ✅ In Scope

- Validate branch
- Review scope + base freshness
- Collect conventional-commit title + body
- Confirm `--head` / `--base` / `--draft`
- Invoke CLI, return URL

### ❌ Out of Scope

- Reviewing → `/rgf-pr-review`
- Feedback → `/rgf-pr-apply-feedback`
- Merge / close → `/rgf-pr`
- CI/CD → `/rgf-pipeline-analyzer`

### 🚫 Do Not

- ❌ Create from protected branch
- ❌ Create without upstream — push first
- ❌ Merge after creation
- ❌ Add reviewers without approval
- ❌ Force-push without confirmation in one invocation

## 🔁 Delegation Rules

| User Intent | Delegate To | Reason |
|-------------|-------------|--------|
| Create a PR | This skill | Branch validation + title/desc |
| Review / inline / apply feedback | review sibling skills | Per their scope |
| Merge / close / reopen | `/rgf-pr` | Lifecycle operation |
| Check CI | `/rgf-pipeline-analyzer` | Pipeline health |

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Skip base freshness" | Stale base produces hidden merge conflicts |
| "Just run it, skip approval" | Command must be confirmed first |
| "PR looks good, merge it" | Out-of-scope; redirect to `/rgf-pr` |

## Red Flags

- 🚩 "Skip the base check" — Stop.
- 🚩 "Create from main" — Protected. Stop.
- 🚩 "Merge after creating" — → `/rgf-pr`.
- 🚩 CLI fails → improvise — Follow Error Handling.

## Test Scenarios

### Scenario 1: Happy Path — `feature/ssh-auth`, upstream OK. "create a PR" → validates, invokes CLI, returns URL.

### Scenario 2: Negative — "review PR #42" → NOT loaded. → `/rgf-pr-review`.

### Scenario 3: Boundary — PR created, "merge it" → Refuses. → `/rgf-pr`.

### Scenario 4: Error — Base outdated → rebase advised, stops. No `pr create`.

### Scenario 5: Error — No upstream → `git push -u`, stops. No `pr create`.

## Success Criteria

- [ ] PR URL returned
- [ ] Branch validated (not protected, has upstream)
- [ ] Base freshness confirmed
- [ ] User confirmed command

## Common Mistakes

- ❌ **PR from protected branch** — Validate current branch.
- ❌ **Skipping base check** — Always verify merge-base.
- ❌ **Missing conventional prefix** — Prompt user.

## Trigger Keywords

| English | 中文 |
|---------|------|
| create a PR | 创建 PR |
| submit for review | 提交供审查 |
| draft PR | 草稿 PR |
| merge request | 合并请求 |

## See Also

- `rgf-pr` — close, approve, merge PR lifecycle
- `rgf-pr-review` — initial code review
- `rgf-pr-inline-review` — inline review comments
- `rgf-pr-apply-feedback` — apply reviewer feedback
