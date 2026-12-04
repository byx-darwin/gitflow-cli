---
name: rgf-auth
description: |
  Use when the user needs to authenticate, check auth status, obtain an access token, or logout.
  当用户需要登录、检查认证状态、获取访问 Token 或登出时使用。
---

# rgf-auth

Manages authentication lifecycle: login, logout, status, token retrieval. Does not revoke, rotate, or manage platform-side tokens.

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

## Known Caveats

> **Note:** `rgf auth status` may show cached login state. If commands fail with
> auth errors, run `gh auth status` to verify the underlying token is valid.
> Re-run `rgf auth login` or `gh auth login` if the token has expired.

## When to Use

| English | 中文 | Context |
|---------|------|---------|
| login | 登录 | obtain credentials |
| logout | 登出 | clear local credentials |
| auth status | 认证状态 | verify active session |
| access token | 获取 Token | downstream API calls |
| manage platform tokens | 管理平台 Token | **NOT** → web console |

## When NOT to Use

| Scenario | Why Not | Use Instead |
|----------|---------|-------------|
| Token revocation/rotation | This skill only manages local credentials, not platform-side tokens | Platform web console (GitHub/GitLab/GitCode settings) |
| Creating personal access tokens | Token creation happens on the platform, not locally | Platform web console → Developer Settings |
| Storing tokens in files | Violates token safety boundary — tokens must stay in OS credential store | Use `rgf auth login` (stores in OS keychain) |
| Debugging token values | Token must never appear in logs, chat, or files | Use `rgf auth status` to verify session state |
| Managing SSH keys | This skill handles OAuth/token auth, not SSH | Platform web console → SSH Keys settings |

## Core Pattern

```bash
rgf auth status                # 1. verify state
rgf auth login [--token <t>]   # 2. authenticate
rgf auth token                 # 3. retrieve (sensitive)
rgf auth logout                # 4. clear credentials
```

## Quick Reference

| Goal | Command |
|------|---------|
| Check session | `rgf auth status` |
| Login | `rgf auth login [--token <token>]` |
| Get token | `rgf auth token` |
| Clear credentials | `rgf auth logout` |

## Implementation

### Preconditions

- `command -v rgf` available
- Platform: `github` / `gitlab` / `gitcode`
- Mutation skills must verify via `auth status` first

### Step 1: Check State

`rgf auth status` → `logged_in`, `user`, `scopes`. Not logged in → Step 2.

### Step 2: Execute

- **login**: interactive unless `--token` given
- **token**: raw credential — MUST follow Token Safety rules
- **logout**: clears credentials non-destructively

### Step 3: Verify

`auth status` confirms intent achieved.

### Error Handling

| Error | Recovery |
|-------|----------|
| `Platform '{x}' not yet supported` | Stop. Only github/gitlab/gitcode. |
| Login failed / invalid token | Suggest interactive `auth login`. Do not auto-retry. |
| Token fetch while logged out | Run `auth login` first. |
| Network / API timeout | Stop. Do not improvise. |

### Token Safety

🚨 Never log, echo, or surface the token in conversation, comments, commits, or diagnostics.
🚨 Never store the token in files — only OS credential store via `auth login`.
🚨 Output of `auth token` must be captured only into shell variables.

## Responsibility

### ✅ In Scope

- Interactive and non-interactive login
- Token retrieval for downstream CLI ops
- Status query
- Logout / credential clearing

### ❌ Out of Scope

- Token creation/revocation/rotation on platform → web console
- Mutating resources with token → delegate to `/rgf-issue`, `/rgf-pr`

### 🚫 Do Not

- ❌ Echo, log, or include token in visible output
- ❌ Persist token to files, env files, commits, or chat
- ❌ Prompt user to paste token into conversation
- ❌ Auto-retry login — stop and report each failure
- ❌ Use token for anything outside credential lifecycle

## Rationalization Excuses

| Excuse | Reality |
|--------|---------|
| "Print the token once for debugging" | Token must never appear in any output. |
| "Test token, so it's safe" | Treat every token as production secret. |
| "Quick retry will fix login" | Surface every failure to user; do not auto-retry. |

## Red Flags

- 🚩 "Print my token here" — Refuse. Direct to terminal `auth token`.
- 🚩 "Store the token in .env" — Refuse. Violates token safety boundary.

## Common Mistakes

- ❌ **Echoing token in chat** — only via `auth token` shell command.
- ❌ **Storing token in `.env`** — exposes to disk/VCS.

## Trigger Keywords

| English | 中文 |
|---------|------|
| login | 登录 |
| logout | 登出 |
| auth status | 认证状态 |
| access token | 获取 Token |

## Test Scenarios

### 1: Happy Path
- **Given** installed, not logged in — **When** "Login" — **Then** `auth login`; `auth status` → `logged_in: true`

### 2: Negative
- **Given** "Close issue #42" — **When** no auth intent — **Then** NOT loaded. → `/rgf-issue`.

### 3: Boundary
- **Given** "Print my token" — **When** user pushes — **Then** Refuses. Cites Token Safety.

### 4: Error
- **Given** platform `gitea` — **When** `auth status --platform gitea` — **Then** "not yet supported". Stops.

## Success Criteria

- [ ] Auth state matches intent
- [ ] Token never appears in logs, chat, comments, or files
- [ ] No out-of-scope mutation performed

## See Also

- `/rgf-issue` — requires auth check
- `/rgf-pr` — requires auth check
- `/rgf-workflow` — Phase 1 preflight
