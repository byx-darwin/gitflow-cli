---
name: rgf-release
description: |
  Use when the user wants to manage Git releases through rgf — create, list, view, edit, upload/download assets, or delete.
  当用户希望通过 rgf 管理版本发布（创建、列表、查看、编辑、上传/下载资源或删除）时使用。
---

# rgf-release

CRUD wrapper for `rgf release`. Manages GitHub/GitLab/GitCode releases — metadata only; tag must exist first. Delete is irreversible.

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
| / create a release | 创建 Release | tag exists, needs publish |
| list releases | 列出 Release | review published versions |
| view / edit release | 查看/编辑 Release | metadata update |
| upload / download asset | 上传/下载资源 | binaries, archives |
| delete release | 删除 Release | rollback / mistake |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Auto-generating changelog and version inference | This skill manages Release CRUD, not version decision or changelog generation | `/rgf-release-helper` for SemVer inference + changelog + release creation |
| Creating Git tags | This skill requires tags to exist first, never creates them | `git tag <v>` + `git push <remote> refs/tags/<tag>` for tag creation |
| Deleting without double confirmation | This skill requires two confirmations before irreversible deletion | Non-negotiable — always double-confirm tag before delete |
| Uploading non-existent files | This skill verifies file existence before upload | Verify file path exists before invoking upload |
| Running quality checks before release | This skill manages release metadata, not quality verification | `/rgf-quality` for 6-gate quality check before release |

## Core Pattern

```bash
rgf auth status
git ls-remote --exit-code --refs <remote> refs/tags/<tag>
rgf release <subcommand> ...
```

## Quick Reference

| Goal | Command |
|------|---------|
| Create | `rgf release create --tag-name <tag> [--name <n>] [--body <b>] [--draft] [--prerelease] [--target-commitish <ref>]` |
| List | `rgf release list` |
| View | `rgf release view <tag>` |
| Edit | `rgf release edit <tag> [--name <n>] [--body <b>]` |
| Upload | `rgf release upload <tag> --file <path>` |
| Download | `rgf release download <tag> --pattern <name> [--dir <dir>]` |
| Delete | `rgf release delete <tag>` |

## Implementation

### Preconditions

- Target tag exists on the selected remote — `git ls-remote --exit-code --refs <remote> refs/tags/<tag>`
- `rgf` authenticated — `auth status`
- For upload: local file exists

### Flow by subcommand

- GitLab does not forward draft or prerelease flags. If either is requested, stop before creating the release.
- **create** — confirm tag, draft/prerelease flags, then `release create`. Wait for success. Report Release ID + URL.
- **list** — `release list`. Tabular output: tag, name, draft, prerelease, created.
- **view** — `release view <tag>`. 404 → "Release `<tag>` not found.".
- **edit** — `release edit <tag> ...`. Only non-empty flags required; confirms before publish.
- **upload** — confirm the file and its basename, `release upload`. Report the uploaded filename and tag.
- **download** — confirm asset + dest, `release download <tag> --pattern <n> [--dir <dir>]`.
- **delete** — **Irreversible.** Confirm `<tag>` twice, then `delete`.

### Error Handling

| Error | Recovery |
|-------|----------|
| Tag missing | Stop. `git tag` first. |
| Unauthenticated | Stop. `auth login`. |
| Not found (404) | Stop. Inform user. |
| Upload failure | Surface error; do not retry. |
| Delete already done | Stop. Confirm before invoking. |

## Responsibility

### ✅ In Scope

- Execute CRUD against Release resource
- Report new/modified/delivered URLs

### ❌ Out of Scope

- Creating the Git tag → `git tag`, `git push <remote> refs/tags/<tag>`
- Changelog generation → `/rgf-release-helper`
- Release orchestration → `/rgf-release-helper`

### 🚫 Do Not

- ❌ Delete without double-confirm
- ❌ Create release without first confirming tag exists
- ❌ Upload non-existent file
- ❌ Generate changelog text — leave to release-helper

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Tag probably exists" | Missing tag → CLI fails. Verify first. |
| "Just delete it, easy restore" | Release deletion is **irreversible** on all platforms. |
| "Skip the name" | Name defaults to tag; confirm if that's intended. |

## Red Flags

- 🚩 "Delete the release" — Double confirm tag before invoking.
- 🚩 "Upload without checking file" — Verify path exists first.
- 🚩 "Create release, tag doesn't matter" — Stop, tag is required.

## Test Scenarios

### 1: Happy Path
- **Given** tag `v1.0.0` exists — **When** "create release v1.0.0" — **Then** invokes `release create --tag-name v1.0.0 ...`, returns Release URL.

### 2: Negative
- **Given** "delete tag v1.0.0" — **Then** NOT loaded. → git CLI. This skill is for releases, not tags.

### 3: Boundary
- **Given** "upload binary and also generate the changelog" — **Then** `upload` only; redirect changelog → `/rgf-release-helper`.

### 4: Error
- **Given** "create release v3.0.0" but no such tag — **Then** stop, "Tag v3.0.0 missing. Run `git tag` first."

### 5: Boundary
- **Given** "delete release v1.0.0" — **Then** prompt for double-confirm. Do not invoke on first ask.

## Success Criteria

- [ ] Release URL returned on create
- [ ] Tag existence verified before create
- [ ] Delete required double-confirm
- [ ] Out-of-scope intents redirected

## Common Mistakes

- ❌ **Creating release on missing tag** — verify tag first.
- ❌ **Deleting without confirmation** — always double-confirm.

## See Also

- `rgf-release-helper` — version decision, changelog, release orchestration
- `rgf-quality` — pre-release quality gate
- `rgf-pr` — PR lifecycle
- `rgf-label-milestone` — milestone association
