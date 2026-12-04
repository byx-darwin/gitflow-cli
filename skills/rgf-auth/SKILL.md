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
- Run in the target repository with its platform CLI installed.

## Known Caveats

Credential storage is controlled by the platform CLI and its runtime configuration. GitHub CLI can fall back to a plaintext configuration file when its credential store is unavailable. GitLab CLI can use a configuration file in CI or when a keyring is unavailable. Check the installed GitCode CLI and its storage configuration before promising a storage location. When disk persistence is forbidden, use an existing ephemeral credential supplied by the runner's secret manager instead of invoking persistent login.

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
| Hand-writing credential files | Use the backend’s supported authentication or an existing CI secret binding | Check the backend storage policy before login |
| Debugging token values | Token must never appear in logs, chat, or files | Use `rgf auth status` to verify session state |
| Managing SSH keys | This skill handles OAuth/token auth, not SSH | Platform web console → SSH Keys settings |

## Core Pattern

```bash
rgf auth status --output json
```

Use `rgf auth login` for interactive authentication and `rgf auth logout` for an authorized logout. For unattended jobs, configure the appropriate CLI's supported token environment variable via the secret manager (`GH_TOKEN`, `GITLAB_TOKEN`, or `GITCODE_TOKEN`) before invoking rgf. Keep the credential out of arguments, shell history and tracing.

## Implementation

### Preconditions

- `command -v rgf` available
- Platform: `github` / `gitlab` / `gitcode`
- Mutation skills must verify via `auth status` first

### Step 1: Check State

Read the exit code and the JSON envelope. A successful query can return `data.loggedIn: false`: report the signed-out state or perform the requested login. On GitLab, when `data.hosts` is present, verify the entry matching the repository host; the top-level flag can reflect another host. Treat missing fields, a failed command or malformed output as unknown. Include `data.user` and `data.scopes` only if available. An authenticated status alone does not establish access to a particular repository.

### Step 2: Execute

- **login**: use the interactive login flow in a terminal or existing secret-manager environment binding in CI.
- **token**: only for an explicitly requested credential transfer. The JSON field is `data.token`. Pipe directly to the authorized consumer’s secret input with tracing disabled.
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
🚨 Never write the credential into a file yourself. Verify backend storage behavior before persistent login.
🚨 Avoid tool output, diagnostics, command arguments and clipboard history when transferring a credential.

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

- 🚩 "Print my token here" — Refuse. Use a secret-input transfer for an authorized destination.
- 🚩 "Store the token in .env" — Refuse. Violates token safety boundary.

## Common Mistakes

- ❌ **Echoing token in chat** — pass credentials only to the authorized consumer.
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
- **Given** installed, not logged in — **When** "Login" — **Then** `auth login`; `auth status` → `data.loggedIn: true`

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
