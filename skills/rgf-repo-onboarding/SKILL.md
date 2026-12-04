---
name: rgf-repo-onboarding
description: |
  Use when generating a project onboarding guide from repo structure, conventions, and toolchain. Chat-only output — never writes files.
  当用户要求生成项目入门指南或总结项目结构和约定时使用 — 输出纯对话，不写入文件。
allowed-tools: Read, Grep, Glob
disallowed-tools: Write, Edit
---

# rgf-repo-onboarding

Read-only onboarding analysis produces a walkthrough in chat and never writes files.
Shell inspection still follows the host's permission rules; this skill does not pre-approve Bash.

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

Use repository evidence to explain setup, conventions, and CI to a newcomer.

## When to Use

| Trigger | 中文 | Redirect |
|---------|------|----------|
| onboarding, walkthrough | 入门指南, 上手 | — |
| how to build / setup / contribute | 如何构建 | — |
| repo conventions | 项目约定 | — |
| PR review | 审查 PR | → `rgf-pr-review` |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Writing the onboarding guide to a file | This skill outputs to chat only | Handle the separate writing request outside this read-only skill |
| Performing PR code review | This skill generates onboarding walkthroughs, not code reviews | `/rgf-pr-review` for PR code review |
| Installing dependencies or hooks | This skill describes setup steps, never executes installs | User runs install commands manually |
| Editing CI configuration or manifests | This skill is read-only analysis, never modifies project files | Edit workflow files or manifests directly |
| Cloning or managing repositories | This skill generates guides for existing repos, not repo operations | `/rgf-repo` for clone/list/create/sync operations |
| Fabricating CI steps without evidence | This skill cites only actual `.github/workflows/` files | Omit CI section when no workflows exist |

## Core Pattern

```bash
git remote -v && git remote show origin | grep 'HEAD branch'
ls -F && head -5 README.md 2>/dev/null
ls Makefile Cargo.toml package.json go.mod 2>/dev/null
make help 2>/dev/null; ls .github/workflows/ 2>/dev/null
git log --oneline -10 && git branch -r | head -5
```

## Preconditions

```bash
repo_root=$(git rev-parse --show-toplevel) || exit 1
cd "$repo_root" || exit 1
command -v git
```

Detect language via manifest: `Cargo.toml` · `package.json` · `pyproject.toml` · `go.mod` · `pom.xml` · `Makefile`.

## Steps

1. **Detect** — `git remote -v` + `ls -F`. Map language + default branch.
2. **Toolchain** — `ls Makefile Cargo.toml package.json 2>/dev/null; make help 2>/dev/null`. Makefile first, native CLI fallback.
3. **Conventions** — `rustfmt.toml`, `commitlint`, `git log -15`, `git branch -r | head -10`.
4. **CI** — `ls .github/workflows/`. Cite actual; never invent.
5. **Synthesize** — Sections: overview · prereqs · quickstart · tree · conventions · CI · resources. Stay in chat.

## Quick Reference

| Goal | Action |
|------|--------|
| Toolchain | Manifest → Cargo.toml / package.json / go.mod / ... |
| Build/test/lint | `make help` → native CLI fallback |
| Lint/fmt/commit | `rustfmt.toml`, `commitlint`, `git log -15` |
| CI | `.github/workflows/*` — cite actual only |

## Responsibility

**In:** read-only analysis · synthesize walkthrough · chat output.

**Out:** writing files · editing configs/CI · installs · repo pages (→ `rgf-repo`).

### 🚫 Do Not

- ❌ Auto-write the guide — ask explicit consent first
- ❌ Fabricate CI steps — cite existing workflow files only
- ❌ Execute installs — describe only
- ❌ Edit manifests or `.pre-commit-config.yaml`

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Save the output" | User decides — never auto-write |
| "Missing CI is fine" | Omit CI section when absent |
| "Install hooks for them" | Describe only; do not execute |
| "Infer build from README" | Verify with actual manifest + `make help` |

## Red Flags

- 🚩 "Save as `docs/ONBOARDING.md`" — handle as a separate writing task
- 🚩 "Skip conventions" — conventions are non-negotiable
- 🚩 "Assume CI checks" — must cite real `.github/workflows/` config
- 🚩 "Install the hooks" — describe, do not execute

## Error Handling

| Error | Recovery |
|-------|----------|
| Not a git repo | Run inside repo (`cd` or `git clone`) |
| No Makefile/CI | CLI fallback / Omit CI section |
| Ambiguous manifests | Parse top two; multi-language sections |
| README missing | Skip prereqs summary |

## Test Scenarios

### 1: Happy Path
- **Given** Rust workspace · **When** "generate onboarding" · **Then** Walkthrough in chat

### 2: Negative
- **Given** "merge my PR?" · **Then** → `rgf-pr` (NOT loaded)

### 3: Boundary
- **Given** "save as `docs/ONBOARDING.md`" · **Then** route to a separate writing task

### 4: Error
- **Given** No Makefile/CI · **Then** Native CLI fallback; omit CI section

## Success Criteria

- [ ] Commands derived from actual files (never guessed)
- [ ] Commit/branch conventions from `git log`
- [ ] CI matches real workflow files — no fabrication
- [ ] Chat-only output (no auto-write)
- [ ] Plain-language, newbie-friendly
- [ ] No fabricated CI, no executed installs

## Common Mistakes

- ❌ **Saving the guide without consent** — chat-only unless user explicitly asks.
- ❌ **Fabricating CI steps** — cite only what `.github/workflows/` actually contains.

## See Also

- `rgf-repo` — repo-level writes
- `rgf-auth` — verify login
- `rgf-commit` — commit conventions
- `rgf-label-milestone` — label/milestone CRUD

## Trigger Keywords

| English | 中文 |
|---------|------|
| onboarding, walkthrough, newcomer | 入门指南, 上手, 新人 |
| how to build / setup / contribute | 如何构建, 如何开始 |
| repo conventions, code style | 项目约定, 代码规范 |
| getting started, quick start | 快速开始, 快速上手 |
