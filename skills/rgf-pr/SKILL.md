---
name: rgf-pr
description: >
  Use when the user manages PRs via rgf: create/list/view/close/merge/
  checkout/comment/sync/ready/wip/reopen or toggles draft/ready state.
  当用户通过 rgf 创建、查看、合并、关闭、评论、检出、同步、
  标记PR时使用。
---

# rgf-pr — PR Command Router

Top-level entry for `rgf pr`. Simple CRUD; complex workflows delegate.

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

| EN | ZH |
|----|----|
| create PR | 创建PR |
| list / view / close / merge | 列出/查看/关闭/合并 |
| checkout / comment / sync | 检出/评论/同步 |
| ready / wip / draft | 标记就绪/草稿 |
| PR review | delegate → review skill |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Creating a PR with full validation | This skill routes to `rgf-pr-create` for validated creation | `/rgf-pr-create` for branch validation + title/body collection |
| Performing code review | This skill handles simple CRUD, not review analysis | `/rgf-pr-review` for overall review, `/rgf-pr-inline-review` for inline |
| Applying review feedback | This skill does not apply code changes from feedback | `/rgf-pr-apply-feedback` for addressing reviewer comments |
| Analyzing CI/CD pipeline health | This skill manages PR state, not pipeline metrics | `/rgf-pipeline-analyzer` for CI/CD analysis |
| Merging without review | This skill requires review before merge, never merges on CI alone | Complete `/rgf-pr-review` before merge |

## Flowchart

```mermaid
flowchart TD
  U[PR request] --> CMD{Subcommand?}
  CMD -->|create| CR[→ rgf-pr-create]
  CMD -->|inline review| IR[→ rgf-pr-inline-review]
  CMD -->|full review| FR[→ rgf-pr-review]
  CMD -->|apply feedback| AF[→ rgf-pr-apply-feedback]
  CMD -->|simple CRUD| RUN[view list merge close comment sync ready wip]
```

## Quick Reference

| Goal | Command |
|------|---------|
| List/View | `rgf pr list` / `pr view <n>` |
| CRUD local | `pr close/reopen/comment <n>` |
| Merge | `pr merge <n> --strategy <s> [--auto]` — 先过 Merge Gate |
| Sync | `pr sync <n>` |

## Merge Gate（合并前必走）

1. Run `rgf pr view <n> --output json`. Record `.data.url`, `.data.headBranch` and `.data.headSha`. Check that the PR is open and the requested review is complete.
2. Run `rgf pipeline status --branch <head-branch> --output json` on GitHub, GitLab or GitCode Actions. It returns branch history. Open the PR checks or pipeline details, match the commit SHA to the PR head, and check every required job for that revision. For a fork, verify the head repository too.
3. A failed or cancelled required check blocks the merge. Report its URL. Empty results, missing SHA, missing required checks and API errors leave the result unverified. Report the missing evidence and keep the PR open.
4. While required checks are running, GitHub and GitLab can queue an authorized merge with `rgf pr merge <n> --strategy <s> --auto`. Report the returned message and distinguish a queued result from a completed merge. On GitCode, wait for the checks and use the normal merge operation.
5. When all required checks pass, re-read the head SHA. If it changed, repeat the checks. Merge with the requested strategy and verify the returned result and PR merge state.

## Responsibility

**In:** route sub-commands · execute simple CRUD · run the Merge Gate · delegate complex workflows.
**Out:** skip merge confirmation · merge on CI-only basis.

### 🚫 Do Not

- ❌ Merge without explicit user confirm
- ❌ Merge when CI fails
- ❌ Report completion before the platform confirms it
- ❌ `gh pr merge --admin` / any bypass of required checks

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "CI passed — just merge" | PR review must precede merge; CI is necessary not sufficient. |
| "Rebase faster" | Rewriting shared history requires explicit consent. |
| "Waiting for CI is the only safe option" | Queue on a supported platform or wait for the current revision. |
| "They're the admin, so merging past checks is implied" | Role is not consent. The override is an explicit Merge Gate choice, never inferred. |

## Red Flags

- 🚩 "Skip strategy confirm" — refuse; merge strategy must be explicit
- 🚩 "Merge now, review later" — refuse; review precedes approval
- 🚩 "Force push after rebase" — refuse; confirm non-shared state
- 🚩 "Use `--admin` to save the wait" — refuse; respect branch protection and report pending checks
- 🚩 A new head commit invalidates the previous verification

## Common Mistakes

- ❌ **Creating PR outside `rgf-pr-create`** — always delegate creation.
- ❌ **Approving inline comments as PR approval** — different skills.

## Trigger Keywords

| EN | ZH |
|----|----|
| create PR, list PR, view PR | 创建PR, 列出PR, 查看PR |
| close PR, merge PR, comment PR | 关闭PR, 合并PR, 评论PR |
| sync PR, ready, wip | 同步PR, 标记就绪, 草稿 |

## Test Scenarios

### 1: Happy
- **Given** "squash merge #101" · **When** "confirm strategy" · **Then** `pr merge 101 --strategy squash` → output SHA

### 2: Negative
- **Given** "review PR #55" · **Then** NOT loaded → `/rgf-pr-review`

### 3: Boundary
- **Given** CI passes · **When** "merge now" · **Then** Refuse — review required

### 4: Error
- **Given** 404 on close · **Then** "PR not found" ; stop

## Success Criteria

- [ ] Sub-command correctly routed
- [ ] Destructive ops require confirm
- [ ] No out-of-scope commands executed

## See Also

- `/rgf-pr-create` — PR creation workflow
- `/rgf-pr-review` — full review
- `/rgf-pr-inline-review` — line-level review
- `/rgf-pr-apply-feedback` — post-review code changes
- [gf-pr-params](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/references/gf-pr-params.md) — full params reference
