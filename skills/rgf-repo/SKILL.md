---
name: rgf-repo
description: |
  Use when the user needs to clone, list, create, inspect statistics, sync forks, or view details of a git repository via rgf.
  当用户需要通过 rgf 列出、克隆、创建、同步或查看仓库时使用。
---

> **[PLANNED]** The `rgf repo` command group is not yet implemented. The commands documented below (`rgf repo clone`, `rgf repo list`, etc.) do not currently exist in the CLI. Use `git clone`, `gh repo list`, etc. as alternatives. See Issue #179.

# rgf-repo

## Overview

Encapsulates read and write operations for `rgf repo`. Covers `clone/list/stats/view` (read-only) and `create/sync` (write operations require confirmation).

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
| clone / 拉代码 | clone, 拉代码 | — |
| list / my repos | 列出仓库, repo list | — |
| 仓库统计 | 统计, stars, forks | — |
| 仓库信息 | 仓库详情, 查看 | — |
| create / new repo | 创建仓库, 新建 | — |
| sync fork / 同步 fork | 同步 fork, upstream | — |
| PR workflow | — | → `rgf-pr` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Generating a project onboarding guide | This skill performs repo operations, not onboarding analysis | `/rgf-repo-onboarding` for read-only onboarding walkthrough |
| Pushing without explicit confirmation | This skill requires user confirmation before all push operations | Non-negotiable — always show diff and await user OK |
| Deleting a repository | This skill has no delete subcommand | Platform web UI |
| Creating Pull Requests | This skill manages repos, not PRs | `/rgf-pr` for PR lifecycle operations |
| Auto-adding upstream remote | This skill requires user to supply upstream URL | Always ask user for upstream URL before adding remote |
| Bulk cloning all org repos | This skill requires confirmation before bulk operations | Use `--limit` flag and confirm before bulk clone |

## Core Pattern

```bash
# read-only
rgf repo clone <owner>/<repo> [--dir <d>] [--branch <b>]
rgf repo list [--org <org>] [--visibility public|private] [--language <l>]
rgf repo stats
rgf repo view [<owner>/<repo>]

# write
rgf repo create --name <n> --visibility public|private [--init]
rgf repo sync
```

## Quick Reference

| Goal | Command | Note |
|------|---------|------|
| Clone | `rgf repo clone <owner>/<repo>` | `--dir`, `--branch` |
| List | `rgf repo list` | `--org`, `--visibility`, `--language` |
| Stats | `rgf repo stats` | requires `gh` |
| View | `rgf repo view [<owner>/<repo>]` | current dir if empty |
| Create | `rgf repo create --name <n> --visibility <v> [--init]` | **write** |
| Sync | `rgf repo sync` | requires `upstream` |

## Preconditions

```bash
command -v rgf                        # CLI installed
rgf auth status --platform github     # Authenticated
test -d .git && git rev-parse --show-toplevel # Inside repo (sync/view/stats)
```

## Responsibility

**In:** select sub-command · run read-only ops · prepare write ops with confirmation.

**Out:** push without confirmation · create repo without visibility prompt · add upstream silently.

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Add upstream for them" | User supplies upstream URL — never guess |
| "Push after sync" | Push always requires confirmation |
| "Visibility default OK" | Explicitly ask public/private |
| "Clone then explain" | Explain first, then execute |

## Red Flags

- 🚩 User asks to "delete a repo" — unsupported; use platform web UI
- 🚩 "Force push after sync" — show diff, require explicit confirmation
- 🚩 "Clone all repos from org" — use `--limit`; confirm before bulk ops
- 🚩 `repo create` non-interactively — must confirm name + visibility

## Error Handling

| Error | Recovery |
|-------|----------|
| `gh` missing for `stats` | Omit stats, warn user to install GitHub CLI |
| Unauthenticated | Prompt `rgf auth login` |
| Not in git repo (sync/view) | Switch to repo dir or clone first |
| `upstream` remote missing (sync) | Prompt user for upstream URL before fetch |
| Clone — repo not found | Report exit code, suggest typo check |
| Create — name taken | Suggest alternative name |
| Sync — merge conflict | Stop, show files, ask user to resolve |

## Flowchart

```mermaid
flowchart TD
  A[Start] --> B{Sub-command?}
  B -->|clone| C[Confirm dir/branch] --> END
  B -->|list| D[Build filters] --> END
  B -->|view| F[View current or specified] --> END
  B -->|stats| E{gh installed?}
  E -->|yes| F2[Run stats] --> END
  E -->|no| W[Warn: install gh] --> END
  B -->|create| G[Confirm name + visibility] --> END
  B -->|sync| H{upstream exists?}
  H -->|yes| SF[git fetch upstream]
  H -->|no| UP[Ask upstream URL] --> SF
  SF --> MG[merge upstream/main]
  MG -->|conflict| CF[Stop, show conflicts] --> END
  MG -->|ok| PUSH{Push confirmed?}
  PUSH -->|yes| PS[git push origin] --> END
  PUSH -->|no| END
  END[End]
```

## Test Scenarios

### 1: Happy Path
- **Given** `gh` installed · **When** "stats for this repo" · **Then** Run `repo stats`, output Markdown table

### 2: Negative
- **Given** "create a PR" · **When** asked to load `rgf-repo` · **Then** NOT loaded — `rgf-pr` handles PRs

### 3: Boundary
- **Given** sync with merge conflict · **When** `git merge` fails · **Then** Stop, show conflicts, do NOT push

### 4: Error
- **Given** `gh` missing · **When** "stats" · **Then** Omit stats, warn

## Success Criteria

- [ ] Correct sub-command per trigger
- [ ] Read-only ops execute without confirmation
- [ ] Write ops require confirmation
- [ ] Stats degrade if `gh` missing
- [ ] Stop on sync conflict

## Common Mistakes

- ❌ **Pushing after sync without explicit confirmation** — push requires user OK.
- ❌ **Auto-adding upstream remote** — always ask user for upstream URL.

## See Also

- `rgf-repo-onboarding` — onboarding after clone
- `rgf-auth` — auth before clone/create
- `rgf-workflow` — workflow may start with `repo clone`

## Trigger Keywords

| English | 中文 |
|---------|------|
| clone, pull, fetch | 克隆, 拉代码 |
| list repos, my repos | 列出仓库, 我的仓库 |
| repo stats, stars, forks | 仓库统计, 数据 |
| repo info, view repo | 仓库详情, 查看仓库 |
| create repo, new repo | 创建仓库, 新建 |
| sync fork, merge upstream | 同步 fork, 上游同步 |
