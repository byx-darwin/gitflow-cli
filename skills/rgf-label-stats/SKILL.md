---
name: rgf-label-stats
description: |
  Use when the user wants Issue label statistics — group counts by label, priority health, and unclassified Issue identification.
  当用户希望分析 Issue 标签分布（按标签分组计数、优先级分布、未分类 Issue 识别）时使用。
allowed-tools: Read, Grep, Glob
disallowed-tools: Write, Edit
---

# rgf-label-stats

Read-only label analytics. Queries `rgf label list`, then `rgf issue list --label` per label and per priority. Produces a unified report: label group counts, priority distribution with health indicators, and unclassified Issue identification. Propose fixes — never mutate.
CLI calls still follow the host's permission rules; this skill does not pre-approve Bash.

See [full label taxonomy](../../docs/references/gf-label-stats-taxonomy.md) for canonical label category reference.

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
| show label statistics | 显示标签统计 | health check |
| label distribution | 标签分布 | backlog grooming |
| unclassified issues | 未分类 Issue | triage backlog |
| triage all unclassified | 对所有未分类 triage | **NOT** → `rgf-issue-triage` |
| delete unused label | 删除无用标签 | **NOT** — read-only skill |
| modify issue labels | 修改标签 | **NOT** → `rgf-issue-triage` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Applying labels to Issues | This skill is strictly read-only analytics | `/rgf-issue-triage` for batch Issue classification and labeling |
| Creating or editing label definitions | This skill reads label data, not manages label metadata | `/rgf-label-milestone` for label/milestone CRUD |
| Analyzing a single Issue's requirements | This skill analyzes label distribution across all Issues | `/rgf-issue-review` for individual Issue requirement review |
| Deleting unused labels | This skill never mutates labels or Issues | `/rgf-label-milestone` for label deletion |
| Estimating Issue counts | This skill uses exact CLI output only, never estimates | Run `rgf issue list --label` directly for counts |

## Core Pattern

```bash
rgf label list
rgf issue list --label "<l>" --state open
rgf issue list --state open
```

## Quick Reference

| Goal | Command |
|------|------|
| All labels | `rgf label list` |
| Filter by label | `rgf issue list --label "<l>" --state open` |
| All open Issues | `rgf issue list --state open` |

## Implementation

### Preconditions

- `rgf` authenticated
- Read-only; no Issue/label mutation

### Step 1–7 Summary

1. Load labels via `label list`; capture name/color/description.
2. Per label: `issue list --label "<l>" --state open`; record open + closed; share = total/Σ.
3. Verify coverage — read `pagination.truncated` from the response. If `truncated` is
   `true`, the fetch hit the limit and more Issues exist. Re-run with a higher `--limit`, or
   state the partial coverage explicitly in the report. Never present a truncated fetch as a
   complete count.
4. Priority health: `issue list --label "priority:<p>" --state open` — thresholds: <10% urgent 🟢 · 10–20% 🟡 · >20% 🔴.
5. Unclassified: load all open; compare labels vs taxonomy.

| Category | Action |
|----------|--------|
| Fully unlabeled | → `rgf-issue-triage` |
| Missing type | add type |
| Missing priority | add priority |

6. Report: priority-ranked, with suggested actions.
7. Propose (never mutate):

| Finding | Recommendation |
|---------|----------------|
| unlabeled > 30% | run `rgf-issue-triage` |
| urgent share high | recalibrate |
| pile-up | clear backlog |

### Error Handling

| Error | Recovery |
|-------|----------|
| Auth failure | Stop. `auth login`. |
| Label API failure | Skip label; continue. |
| >1000 Issues | `rgf issue list` defaults to a 1000-item cap. On truncation it reports `pagination.truncated: true`; raise the cap with `--limit <N>` and re-run, and state the resulting coverage explicitly in the report. |

## Responsibility

### ✅ In Scope

- Label list + counts
- Priority health scoring
- Unclassified Issue identification
- Improvement recommendations (text only)

### ❌ Out of Scope

- Mutating labels / Issues → `rgf-issue-triage`
- Classifying Issues → `rgf-issue-triage`
- Cleaning up labels → suggest + `rgf-issue-triage`

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Just fix the labels while we're here" | Read-only skill — output recommendations only. |
| "Probable count is close enough" | Always use exact `issue list` output; no estimation. |

## Red Flags

- 🚩 "Just update the labels" — Stop; out of scope.
- 🚩 "Estimate the count" — Always use exact CLI output.

## Test Scenarios

- **Happy**: Given "label stats" — When pipelines execute — Then grouped table + health + unclassified + recommendations.
- **Negative**: Given "label issue #42 as bug" — Then NOT loaded. → `rgf-issue-triage`.
- **Boundary**: Given "stats then fix unlabeled" — Then output report only; redirect → `rgf-issue-triage`.
- **Idempotency**: Run twice — identical outputs.

## Success Criteria

- [ ] All labels counted
- [ ] Priority health scored with thresholds applied
- [ ] Unclassified Issues identified with categories
- [ ] No mutation performed

## Common Mistakes

- ❌ **Double-counting** — each label standalone; note overlaps.
- ❌ **Inconsistent normalization** — always map synonyms.

## See Also

- `rgf-issue-triage` — apply labels based on stats findings
- `rgf-label-milestone` — label CRUD operations
