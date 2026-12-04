---
name: rgf-issue
description: |
  Use when the user needs to manage issues via rgf — create, edit, list, view, close, reopen, comment, list comments, or manage labels.
  当用户需要通过 rgf 管理 Issue（创建、编辑、列表、查看、关闭、重新打开、评论、查看评论、标签）时使用。
---

# rgf-issue

## Overview

Manage individual Issues, their text, lifecycle, labels and comments with `rgf issue`.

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

| Trigger | 中文 | Redirect |
|---------|------|----------|
| create / open | 创建 Issue | — |
| list / view | 列出 Issue | — |
| edit title or body | 编辑标题或正文 | — |
| view / show #N | #N 详情 | — |
| close / resolve | 关闭 Issue | — |
| reopen | 重新打开 | — |
| add comment | 添加评论 | — |
| list comments / show comments | 查看评论 | — |
| add label | 添加标签 | — |
| full workflow | 全流程 | → `rgf-issue-create` |
| analyze requirements | — | → `rgf-issue-review` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Interactive guided Issue creation | This skill wraps raw CRUD subcommands, not the full interactive workflow | `/rgf-issue-create` for guided title/body/label collection |
| Analyzing Issue requirement quality | This skill performs CRUD operations, not requirement analysis | `/rgf-issue-review` for three-dimension scoring |
| Batch classifying all open Issues | This skill operates on individual Issues, not bulk triage | `/rgf-issue-triage` for batch type+priority classification |
| Deleting Issues | `rgf issue` has no delete subcommand | Platform web UI |

## Core Pattern

```bash
rgf issue create --title <t> --body <b> --label <l> --assignee <a>
rgf issue list [--state open|closed|all] [--label <l>] [--limit <n>]
rgf issue view <number>
rgf issue edit <number> --title <t>
rgf issue edit <number> --body-file <path>
rgf issue close <number>
rgf issue reopen <number>
rgf issue comment <number> --body <text>
rgf issue comments <number>
rgf issue add-label <number> --label <l>
rgf issue remove-label <number> --label <l>
```

## Preconditions

```bash
git rev-parse --is-inside-work-tree
command -v rgf
rgf auth status
```

## Quick Reference

| Goal | Command | Precondition |
|------|---------|--------------|
| Create | `issue create --title <t> --label <l>` | Auth |
| List | `issue list [--state] [--label] [--limit]` | In repo |
| View | `issue view <number>` | Issue exists |
| Edit | `issue edit <number> --title <t>` or `--body <text>` / `--body-file <path>` | Send only the intended fields |
| Close | `issue close <number>` | Issue open |
| Reopen | `issue reopen <number>` | Issue closed |
| Comment | `issue comment <number> --body <text>` | Issue exists |
| Comments | `issue comments <number>` | Issue exists |
| Add label | `issue add-label <number> --label <l>` | Issue exists |
| Remove label | `issue remove-label <number> --label <l>` | Issue exists |

## Flowchart

```mermaid
flowchart TD
    U[User intent] --> CMD{Subcommand?}
    CMD -->|create| AUTH[auth status ok?]
    AUTH -->|no| STOP1[refuse — need login]
    AUTH -->|yes| CREATE[issue create]
    CMD -->|list| LIST[issue list]
    CMD -->|view| VIEW[issue view]
    CMD -->|close| CONF{confirm?}
    CONF -->|yes| CLOSE[issue close]
    CONF -->|no| STOP2[abort]
    CMD -->|reopen| REOP[issue reopen]
    CMD -->|comment| ISS{confirm?}
    ISS -->|yes| COMM[issue comment]
    ISS -->|no| STOP3[abort]
    CMD -->|comments| COMMENTS[issue comments]
    CMD -->|edit text| EDIT[issue edit]
    CMD -->|add label| ADD[issue add-label]
    CMD -->|remove label| REMOVE[issue remove-label]
```

## Responsibility

**In:** select sub-command · run read or state change · format output · record action.

**Out:** interactive workflow (`rgf-issue-create`) · triage (`rgf-issue-review` · `rgf-issue-triage`) · bulk operations · mutating others' issues without confirmation.

### 🚫 Do Not

- ❌ Bulk-close/list-update — ask user to scope
- ❌ Delete comments — not supported

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "User said close, just do it" | Confirm issue number first |
| "Auth cached, skip status" | Always validate auth |
| "Auto-add label" | Explicit user approval |
| "Already created, don't notify" | Always report created URL |

## Red Flags

- 🚩 "Close all open issues" — scope with user
- 🚩 "Delete issue" — not supported; use platform web UI
- 🚩 "Archive project" — out of scope

## Error Handling

| Error | Recovery |
|-------|----------|
| Not in git repo | `cd` or `git clone` |
| Unauthenticated | `rgf auth login` |
| Issue not found | 404; confirm number |
| Create duplicate | `issue list --search` |
| Rate limit | Pause then retry |
| Label missing | `rgf label list` |
| Close already-closed | no-op + state note |

## Test Scenarios

### 1: Happy Path
- **Given** "create: title=X label=bug" · **Then** `issue create` → output URL

### 2: Negative
- **Given** "do review issue #5" · **Then** → `rgf-issue-review`

### 3: Boundary
- **Given** close already-closed #N · **Then** no-op + state note

### 4: Error
- **Given** auth missing · **Then** `rgf auth login` first

## Success Criteria

- [ ] Correct sub-command per trigger
- [ ] Issue number confirmed for state changes
- [ ] Auth checked before mutation
- [ ] Created issue URL reported
- [ ] Unsupported ops redirected early

## Common Mistakes

- ❌ **Skipping sub-command dispatch** — route by trigger keyword, never assume intent.
- ❌ **Closing without confirmation** — state-change always requires explicit user OK.

## See Also

- `rgf-issue-create` — interactive creation
- `rgf-issue-review` — requirement analysis
- `rgf-issue-triage` — classification
- `rgf-issue-decompose` — batch decomposition into dependency-ordered Issues
- `rgf-label-milestone` — labels/milestones
- `rgf-workflow` — end-to-end workflow
- `rgf-pr` — PR linking

## Trigger Keywords

| English | 中文 |
|---------|------|
| create issue, open issue | 创建 Issue |
| list issues, view issues | 列表 Issue |
| show #N, view #N | 查看 #N |
| close issue, resolve | 关闭 Issue |
| reopen issue | 重新打开 |
| add comment | 添加评论 |
| list comments, show comments | 查看评论 |
| add label, tag | 添加标签 |
