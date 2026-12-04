---
name: rgf-issue-create
description: |
  Use when the user wants to create a new Issue through rgf — interactive title, description, label collection.
  当用户希望通过 rgf 创建 Issue（交互式标题、描述、标签收集）时使用。
---

# rgf-issue-create

Interactive workflow that collects title, description, optional labels/assignee, then invokes `rgf issue create` and returns the new Issue URL.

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
| create an issue | 创建 Issue | bug / feature report |
| open an issue | 打开 Issue | new work item |
| file a bug | 上报缺陷 | corresponds to `--label bug` |
| new feature issue | 功能 Issue | corresponds to `feat:` prefix |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Analyzing Issue requirement quality | This skill creates Issues, not analyzes their quality | `/rgf-issue-review` for requirement completeness analysis |
| Batch classifying open Issues | This skill creates one Issue at a time | `/rgf-issue-triage` for bulk classification |
| Editing existing Issue fields | This skill only creates new Issues | `/rgf-issue` for edit/close/reopen/comment operations |
| Viewing or listing Issues | This skill only creates, never reads existing Issues | `/rgf-issue` for list/view/comment operations |

## Core Pattern

```bash
rgf auth status
rgf issue create --title "<prefix>(scope): summary" --body "<md>" [--label <l>...]
```

## Quick Reference

| Goal | Command |
|------|---------|
| Create | `rgf issue create --title "<title>" --body "<md>" [--label <l>] [--assignee <u>]` |
| Add label | append `--label <label>` (repeatable) |

**Title prefixes:** `feat:` `fix:` `docs:` `refactor:` `chore:` `test:` `perf:`

## Implementation

### Preconditions

- `rgf` authenticated — `auth status`
- Title non-empty; starts with conventional-commit prefix

### Step 1: Title — conventional prefix + scope. Example: `fix(auth): login redirect loops on expired token`.

### Step 2: Body — Markdown template. Before filling it in, check **vertical slice**: does this ticket cover one end-to-end narrow path, or only a single layer (e.g. "only touch the data layer")? A layer-only ticket must be rejected or reshaped — see [vertical-slice.md](../rgf-issue-decompose/references/vertical-slice.md)'s Slice Test and Horizontal-Layering Rejects table for the exact judgment this repo applies.

```markdown
## Context

## Goal

## Acceptance Criteria
- [ ] … (state what observation would prove this false)
- [ ] …
```

Each Acceptance Criteria line must name the observation that would prove it false — never restate the Goal. Reject a criterion that is already true on the base commit (it constrains nothing) or merely repeats the Goal in checklist form. A criterion that observes *this* ticket's own behavior but cannot be checked until another ticket merges is not rejected — it stays here with a `Blocked by: #N` note (see [falsifiable-criteria.md](../rgf-issue-decompose/references/falsifiable-criteria.md)'s Shape 2 vs. blocked-criterion distinction); only reject a criterion whose observed behavior actually belongs to another ticket's deliverable.

### Step 3: Labels — optional. Common: `bug`, `enhancement`, `documentation`, `high-priority`, `good-first-issue`. Omit flag if none.

### Step 4: Assignee — optional. Provide login. Skip if absent.

### Step 5: Invoke. Confirm. `rgf issue create ...`. Parse output, extract + return Issue URL.

### Error Handling

| Error | Recovery |
|-------|----------|
| Auth failure | Stop. `auth login`. |
| Title empty / no prefix | Stop. Prompt again. |
| API error (4xx) | Surface message; do not retry. |
| Network timeout | Surface; do not retry. |

## Responsibility

### ✅ In Scope

- Collect title / body / labels / assignee
- Confirm then invoke CLI
- Return Issue URL

### ❌ Out of Scope

- Analysis → `/rgf-issue-review`
- Classification → `/rgf-issue-triage`
- Comments → `/rgf-issue` (comment subcommand)
- Bulk label ops → `/rgf-label-stats` + `/rgf-issue-triage`

### 🚫 Do Not

- ❌ Create without title prefix verification
- ❌ Skip confirmation before invoking CLI
- ❌ Invent labels — only add if user specifies
- ❌ Auto-assign without user input

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Prefix doesn't matter" | Prefix enables automated triage and routing. |
| "Skip confirmation, trust me" | CLI call is a side effect — always confirm. |
| "Invent a label for them" | Labels are user-defined; never infer. |

## Red Flags

- 🚩 "Just create it" — Collect all fields first, confirm, then invoke.
- 🚩 "Any title is fine" — Enforce conventional prefix.
- 🚩 "Auto-assign someone" — Only if user specifies.

## Test Scenarios

### 1: Happy Path
- **Given** "create a bug issue: `fix(auth): redirect loop`, body filled" — **When** user confirms — **Then** `issue create ... --label bug`, returns Issue URL.

### 2: Negative
- **Given** "review issue #42" — **Then** NOT loaded. → `/rgf-issue-review`.

### 3: Boundary
- **Given** "create issue and also triage all open issues" — **Then** create only; redirect triage → `/rgf-issue-triage`.

### 4: Error
- **Given** "create issue" but `auth status` fails — **Then** stop, prompt `auth login`, do not call create.

### 5: Boundary
- **Given** title without conventional prefix — **Then** stop, prompt user to add prefix.

## Success Criteria

- [ ] Issue URL returned
- [ ] Title has conventional prefix
- [ ] CLI invoked only after confirmation
- [ ] Out-of-scope requests redirected
- [ ] Body covers a vertical, end-to-end slice — a ticket that only touches one layer (e.g. "data layer only") is rejected or reshaped
- [ ] Every Acceptance Criteria line names a falsifiable observation, not a restated Goal

## Common Mistakes

- ❌ **Creating without prefix** — Prompt user first.
- ❌ **Adding inferred labels** — Only user-specified labels.

## See Also

- `/rgf-issue` — Issue CRUD operations
- `/rgf-issue-review` — Issue requirement analysis
- `/rgf-issue-triage` — Issue classification
- `/rgf-issue-decompose` — batch decomposition into dependency-ordered Issues
- [skill-conventions](https://github.com/byx-darwin/gitflow-cli/blob/dev/docs/superpowers/templates/skill-conventions.md) — skill conventions
