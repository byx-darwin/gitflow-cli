---
name: rgf-workflow-batch
description: |
  Use when the user wants to batch-process multiple open Issues through the rgf-workflow four-phase gate, or invokes `/rgf-workflow-batch`. Serial-only, stateless: progress is derived from `.cache/workflows/` on disk every round, never kept in conversation memory.
  当用户希望串行批量对多个 open Issue 依次执行 rgf-workflow 四阶段流程，或调用 `/rgf-workflow-batch` 时使用。
---

# rgf-workflow-batch

Serial outer driver for `rgf-workflow`. Dispatches one fresh subagent per open
Issue via the `Agent` tool (never `fork`), blocks until it finishes
(including its Gate 2→3 approval pause), records a one-line summary, then
re-derives the next Issue from disk. Never modifies `rgf-workflow` itself.

## CLI Requirement

**MUST use `rgf` CLI, NOT `gh` CLI.** `rgf` is the unified multi-platform CLI
for this project (GitHub + GitLab + GitCode); `gh` is GitHub-only.

## Preconditions

- `rgf` installed: `command -v rgf`
- `rgf` authenticated: `rgf auth status`
- `superpowers:brainstorming` and `rgf-issue-create` available (needed only
  when `pending` is empty — see Discussion Mode below)

## When to Use

| English | 中文 | Trigger Context |
|---------|------|-----------------|
| batch process issues | 批量处理 issue | multiple open Issues need full rgf-workflow runs |
| run rgf-workflow on all open issues | 对所有 open issue 跑 rgf-workflow | user wants serial end-to-end automation |
| process the issue backlog | 处理 issue 积压 | backlog clearing, one Issue at a time |
| decompose this into issues | 把这个拆成多个 issue | no pending Issue, user has a large ask |

## Trigger Keywords

| English | 中文 |
|---------|------|
| batch workflow | 批量工作流 |
| process all issues | 处理所有 issue |
| serial driver | 串行驱动器 |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Analyzing a single Issue's requirement quality | This skill dispatches `/rgf-workflow`, it does not analyze requirements | `/rgf-issue-review` for requirement completeness analysis |
| Bulk classifying/labeling open Issues | This skill runs the full four-phase gate per Issue, not classification | `/rgf-issue-triage` for bulk type/priority classification |

## Core Pattern

```bash
rgf issue list --state open --output json
# Require success and pagination.truncated == false before using data.
# On truncation, increase the query --limit. Stop if a complete list is unavailable.
# pending = open issues NOT covered by any active/*.json (status != complete)
#           NOR by any archive/**/*.json contract
# ready = pending Issues whose `Blocked by: #N` refs are all closed
#         (parsed from all open Issues' bodies; missing ref or a cycle
#         aborts the whole run — see references.md § Dependency Resolution)
# if pending empty → Discussion Mode (see references.md)
# else → dispatch Agent(prompt: "/rgf-workflow #<n>") for ready[0], serially
```

## Implementation

Each round, load one complete snapshot of open Issues. If the list command fails, pagination metadata is missing, or truncation persists at the maximum supported query limit, report incomplete coverage and stop before dispatch, Discussion Mode or any completion decision. From that snapshot compute `pending`, then resolve `Blocked by` edges across all
open Issues to derive `ready ⊆ pending` (missing reference or a cycle
aborts the whole run before any dispatch). Empty `pending` triggers
Discussion Mode, then recompute. Otherwise dispatch `ready[0]` via `Agent`
(never `fork`), block until it returns (including Gate 2→3), append a
summary line, and loop. Stop and print the summary table once `pending`
is empty and Discussion Mode already ran with nothing left to create, or
once every remaining `ready` candidate has been attempted this run. Full
algorithm: see `references.md`.

### Parameters

- `--limit N` — stop dispatching after N Issues have been processed this run.
- `--label <label>` — restrict candidate Issues to those carrying `<label>`.

## Responsibility

### ✅ In Scope

- Compute `pending` Issues from disk each round
- Dispatch one `/rgf-workflow` subagent at a time, block on completion
- Trigger Discussion Mode + `rgf-issue-create` when `pending` is empty
- Print run summary

### ❌ Out of Scope

- Any change to `rgf-workflow`'s own phases, gates, or contract schema
- Parallel dispatch (explicitly out of scope — spec §Non-Goals)
- Requirement quality analysis → `/rgf-issue-review`
- Bulk labeling/classification → `/rgf-issue-triage`

### 🚫 Do Not

- ❌ Dispatch the next Issue before the current one's subagent returns
- ❌ Auto-approve a Gate 2→3 pause on the user's behalf
- ❌ Keep batch progress in conversation memory instead of re-deriving it
- ❌ Dispatch via `fork` (forks inherit this conversation's history)

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Dispatch two at once, it's faster" | Out of scope — base branch drift, interleaved approvals. |
| "I already have the pending list from last round" | Recompute from disk every round — stale lists cause duplicate dispatch. |
| "This one failed, abort the whole batch" | Failures are isolated — record and continue. |
| "Skip Discussion Mode, just tell the user there's nothing to do" | Empty `pending` is the documented trigger for Discussion Mode, not a stop condition. |

## Red Flags

- 🚩 About to dispatch a second `Agent` call before the first returned — STOP, this driver is serial-only.
- 🚩 About to reuse a `pending` list computed in an earlier round — STOP, recompute from disk.
- 🚩 About to use `subagent_type: "fork"` — STOP, use a fresh (non-fork) dispatch.

## Test Scenarios

### 1: Happy Path
- **Given** 3 open Issues, none covered by any contract — **When** `/rgf-workflow-batch` runs — **Then** 3 sequential `Agent` dispatches of `/rgf-workflow #<n>`, one at a time, summary table with 3 rows.

### 2: Negative
- **Given** "review issue #42's requirement quality" — **Then** NOT loaded → `/rgf-issue-review`.

### 3: Boundary
- **Given** several pending Issues, one subagent rejected at Gate 2→3 — **Then** driver records it as `rejected` and continues to the next pending Issue, does not abort the batch.

### 4: Error
- **Given** `rgf auth status` fails — **Then** stop before computing `pending`, prompt `rgf auth login`.

### 5: Boundary
- **Given** zero open Issues (or zero uncovered ones) — **When** `/rgf-workflow-batch` runs — **Then** enters Discussion Mode: `superpowers:brainstorming` then `rgf-issue-create` per sub-task, then recomputes `pending` and continues the dispatch loop.

### 6: Boundary
- **Given** 5 pending Issues, `--limit 2` — **When** `/rgf-workflow-batch` runs — **Then** exactly 2 Issues are dispatched this run (not re-truncated per round), then the driver stops even though 3 Issues remain pending.

### 7: Happy Path
- **Given** 3 pending Issues, none declares `Blocked by` — **When** `/rgf-workflow-batch` runs — **Then** dispatch order unchanged from plain `issue.number` ascending (identical to pre-#337 behavior).

### 8: Boundary
- **Given** Issue A declares `Blocked by: #B`, `#B` is closed — **When** `/rgf-workflow-batch` runs — **Then** A's edge to `#B` is dropped, A is dispatched normally.

### 9: Boundary
- **Given** Issue A declares `Blocked by: #B`, `#B` is still open, A is the only pending Issue — **When** `/rgf-workflow-batch` runs — **Then** `ready` is empty, `candidates` is empty, the loop stops without error (not a deadlock — A remains pending for a future round).

### 10: Error
- **Given** Issue A declares `Blocked by: #999`, `#999` does not exist — **When** `/rgf-workflow-batch` runs — **Then** the whole run aborts before dispatching anything, error names `#999` and `#A`.

### 11: Error
- **Given** Issue A declares `Blocked by: #B`, Issue B declares `Blocked by: #A`, both open — **When** `/rgf-workflow-batch` runs — **Then** the whole run aborts before dispatching anything, error prints the cycle path (e.g. `#A → #B → #A`).

### 12: Boundary
- **Given** Issue A declares `Blocked by: #B`; round 1 has `#B` open (A stays pending, not dispatched); round 2 runs after `#B` is closed — **When** `/rgf-workflow-batch` re-derives — **Then** A appears in `ready` and is dispatched, with no state persisted between the two rounds beyond Issue state itself.

### 13: Boundary
- **Given** two pending Issues: A declares `Blocked by: #B` with `#B` still open, and Issue C has no `Blocked by` declaration — **When** `/rgf-workflow-batch` runs a round — **Then** `ready` contains only C (not A, not empty), C is dispatched normally this round while A stays in `pending` for a future round — the loop does not stop just because A is blocked.

### 14: Boundary
- **Given** Issue A declares `Blocked by: #B`; `#B` is still open but is already covered by an active `rgf-workflow` contract (so `#B` does not appear in `pending`) — **When** `/rgf-workflow-batch` resolves dependencies — **Then** A is excluded from `ready` because `#B` is open, even though `#B` never appears in `pending` — confirming Dependency Resolution scans all open Issues, not just `pending`.

### 15: Boundary
- **Given** Issue A declares `Blocked by: #B, #C`; `#B` is closed, `#C` is still open — **When** `/rgf-workflow-batch` resolves dependencies — **Then** A's edge to `#B` is dropped but the edge to `#C` remains, so A stays out of `ready` (not all blockers satisfied).

## See Also

- `/rgf-workflow` — the four-phase engine this driver dispatches, once per Issue
- `/rgf-issue-create` — creates Issues in Discussion Mode
- `/rgf-issue-review` — Issue requirement analysis (not this skill's job)
- [skill-conventions](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/superpowers/templates/skill-conventions.md) — skill conventions
