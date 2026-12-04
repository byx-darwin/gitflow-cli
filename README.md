# rgf

[![CI](https://img.shields.io/github/actions/workflow/status/byx-darwin/gitflow-cli/ci.yml?branch=main)](https://github.com/byx-darwin/gitflow-cli/actions)
[![Release](https://img.shields.io/github/v/release/byx-darwin/gitflow-cli)](https://github.com/byx-darwin/gitflow-cli/releases/latest)
[![Rust 2024](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue)](LICENSE)

**跨平台 Git 工程化工作流编排框架：统一封装 GitHub / GitLab / GitCode 三大平台，配合 AI Agent Skills，覆盖从需求到发布的完整工程循环。**

![rgf 演示](docs/assets/demo.svg)

## 安装

```bash
# Homebrew (macOS)
brew tap byx-darwin/tap && brew install rgf

# 或 Cargo
cargo install gitflow-cli
```

命令已更名为 `rgf`。从旧版升级时，请重新安装，并把脚本中的 `gf` 命令改成 `rgf`。Skills 可通过 `rgf skills install` 安装，新技能使用 `rgf-*` 名称。

## 前置条件

`rgf` 支持两种使用方式，前置依赖不同：只想直接跑 `rgf issue/pr/release` 等 CLI 命令，装完 `rgf` 本体即可用；想用 `/rgf-workflow` 四阶段编排，则还需额外准备 Agent 运行环境与技能来源。

### 纯 CLI 使用

`rgf` 本体只依赖对应平台的 Git CLI，无需 Claude Code、Skills 或 Node.js。安装 `rgf` 后，按 `--platform`（或自动检测）装好对应的 `gh` / `glab` / `gitcode` 即可直接使用，版本要求见[平台支持](#平台支持)。

### Agent 编排使用

要跑 `/rgf-workflow` 四阶段工作流，还需先准备好 Agent 运行环境与技能来源：

| 依赖 | 要求 | 说明 |
|------|------|------|
| **Claude Code** | 近期版本 | Agent 运行环境。推荐[原生安装](https://code.claude.com/docs/en/setup)（`curl -fsSL https://claude.ai/install.sh \| bash`，自带二进制、无需 Node.js）；若用 npm 安装则需 Node.js 22+。 |
| **技能来源** | `superpowers` 或 `mattpocock-skills` 之一 | `/rgf-workflow` 的编排引擎来自其中之一。**未安装任一来源时 `rgf skills install` 会硬阻断并中止。** |
| **Node.js** | **≥ 22.20.0** | 仅安装 `mattpocock-skills` 来源时需要——`claude plugins install mattpocock-skills` 与 `npx skills@latest` 都会拉起 `mattpocock/skills` 工具链（其 `skills` CLI 要求 Node ≥ 22.20.0）。`superpowers` 为纯 skills，无需 Node.js。先运行 `node --version` 确认。 |

安装技能来源（任选其一，装完再执行下面的「30 秒上手」）：

```bash
claude plugins install superpowers        # 全自动流水线
claude plugins install mattpocock-skills  # 人工驾驶流水线（需 Node.js ≥ 22.20.0）
# 或
npx skills@latest add mattpocock/skills   # 需 Node.js ≥ 22.20.0
```

## 30 秒上手

### Agent 编排路径

```bash
# 0. 先装好前置条件：Claude Code + 技能来源（见上「前置条件 > Agent 编排使用」）

# 1. 安装 Skills（项目级，跟随仓库）
rgf skills install

# 2. 验证
rgf skills list     # 应看到 29 个 rgf-* skills
rgf --version

# 3. 在 Agent 平台中进入四阶段工作流
/rgf-workflow 我要做 X
```

一次修多个 Issue 时，在 agent 中输入 `/rgf-workflow #12 #14 #20`。它按依赖和优先级串行处理，每项使用独立合同。中断后用 `/rgf-workflow resume <queue-id>` 继续。[多 Issue 用法](skills/rgf-workflow/references/issue-queue.md)

### Claude Code Plugin 安装入口

只想先在 Claude Code 中发现和试用这些技能，也可以直接从本仓库安装 Plugin，无需先安装 `rgf` 二进制：

```text
/plugin marketplace add byx-darwin/gitflow-cli
/plugin install gitflow-cli@gitflow-cli-skills
```

Plugin 加载仓库 `skills/` 中同一份技能内容，调用名称带 `gitflow-cli:` 前缀，
例如 `/gitflow-cli:rgf-workflow`。技能中执行 `rgf` 命令时仍需安装 `rgf`；
`rgf skills install` 仍是直接安装无前缀技能到各 Agent 的主路径。
两条路径的技能清单由 `make check-agent-sync` 校验同步。

### 仅用 CLI 路径

不需要 Claude Code / Skills，装好 `rgf` 和对应平台 CLI 即可直接操作：

```bash
# 1. 安装 rgf
brew tap byx-darwin/tap && brew install rgf   # 或 cargo install gitflow-cli

# 2. 登录对应平台（自动检测或用 --platform 指定）
rgf auth login

# 3. 直接使用底层命令
rgf issue list
rgf pr create --title "fix: xxx" --body "..."
```

## 平台支持

### Git 平台

`rgf` 统一封装三大 Git 平台差异，`--platform` 自动检测或手动指定：

| 平台 | CLI 依赖 | 特性 |
|------|---------|------|
| **GitHub** | `gh` (v2.0.0+) | Issue / PR / Release / Review / Pipeline / Repo（含 Enterprise） |
| **GitLab** | `glab` (v1.30.0+) | Issue / PR(MR) / Release / Review / Pipeline / Repo（含自建实例） |
| **GitCode** | `gitcode` (v0.6.0+) | Issue / PR / Release / Review / Commit / Label / Milestone / Actions (tested with 0.19.0) |

```bash
rgf issue list                                  # 自动检测（基于 git remote）
rgf issue list --platform gitlab --output text  # 手动指定平台
```

详见官网[兼容性矩阵](https://byx-darwin.github.io/gitflow-cli/compatibility/)。

### Agent 平台

Skills 可安装到任意支持的 AI Agent 平台，`--agent` 指定目标（不指定则自动检测）。安装位置分项目级（默认，装到当前仓库 `.claude/` 等）与全局级（`-g`，装到 `~/`）。

| Agent | 项目级目录 | 全局级目录 | Stop Hook 支持 |
|-------|-----------|-----------|----------------|
| **Claude Code** | `.claude/skills/` | `~/.claude/skills/` | ✅ |
| **Codex** (OpenAI) | `.codex/skills/` | `~/.codex/skills/` | ✅ |
| **OpenCode** | `.opencode/skills/` | `~/.opencode/skills/` | ❌ 跳过 |
| **Gemini CLI** | `.gemini/skills/` | `~/.gemini/skills/` | ❌ 跳过 |
| **Copilot CLI** | `.copilot/skills/` | `~/.copilot/skills/` | ❌ 跳过 |

## Skill 矩阵

| 层 | Skill | 做什么 |
|----|-------|--------|
| 编排 | `rgf-workflow` | 四阶段全流程编排：需求澄清 → 计划制定 → 执行 → 交付后检查 |
| 编排 | `rgf-quality` | 本地质量门禁：build → test → coverage → format → static → pre-commit |
| Issue | `rgf-issue-create` / `rgf-issue-decompose` / `rgf-issue-review` / `rgf-issue-triage` | 创建 / 垂直切片拆解 / 需求审查 / 分类分流 |
| PR | `rgf-pr-create` / `rgf-pr-review` / `rgf-pr-inline-review` / `rgf-pr-apply-feedback` | 创建 / 6 维审查 / 逐行评论 / 应用反馈 |
| 交付 | `rgf-release-helper` / `rgf-label-stats` / `rgf-pipeline-analyzer` | Release Note / 标签统计 / 流水线健康 |
| 辅助 | `rgf-security-check` / `rgf-precommit` / `rgf-regression` / `rgf-repo-onboarding` | 安全审计 / 预提交 / 回归 / 入门 |

## CLI 命令一览

| 命令 | 用途 |
|------|------|
| `rgf issue {create,list,view,close,reopen,comment}` | Issue 管理 |
| `rgf pr {create,list,view,close,merge,checkout}` | PR 管理 |
| `rgf release {create,list,view,edit}` | 发布管理 |
| `rgf review {comment,approve,request-changes,submit}` | 代码审查 |
| `rgf auth {login,logout,status,token}` | 认证管理 |
| `rgf pipeline {status,logs,jobs,report}` | CI/CD 流水线 |
| `rgf commit {view,diff,patch,comment}` | 提交操作 |
| `rgf label/milestone` | 标签/里程碑管理 |
| `rgf repo {clone,list,create,stats,sync,view}` | 仓库操作 |
| `rgf skills {install,list,uninstall,update}` | Skills 管理 |
| `rgf completions {bash,zsh,fish}` | Shell 补全 |

支持 `--platform github|gitlab|gitcode` 与 `--output json|text|toon|auto`。

### 更新与维护

- `rgf update` — 从 GitHub Releases 自更新 binary（`--check` 仅检查，`--pre` 含预发布，`-y` 跳过确认）
- `rgf skills update` — 从当前 binary 内嵌数据更新已安装 skills（`-g` 全局，`--agent` 指定平台，`--path` 自定义路径）

## 文档与官网

官方网站：<https://byx-darwin.github.io/gitflow-cli>

- [5 分钟快速上手](https://byx-darwin.github.io/gitflow-cli/quickstart/)
- [兼容性矩阵](https://byx-darwin.github.io/gitflow-cli/compatibility/)
- [更新日志](https://byx-darwin.github.io/gitflow-cli/changelog/)
- [用 rgf 开发 rgf：dogfooding 案例](https://byx-darwin.github.io/gitflow-cli/dogfooding/)
- 仓库内文档：[`docs/`](docs/index.md)

## 设计原则

- **步骤化工作流**：每个 skill 有明确步骤顺序，不跳步。
- **先验证再行动**：PR 创建前检查分支与变更；Issue 创建前引导填写模板。
- **生态互补**：本地开发循环（Superpowers）+ 远端协作（rgf）明确分工。
- **多 Agent 兼容**：skills 可安装到 Claude Code / Codex / OpenCode / Gemini / Copilot。
- **质量闸门**：build → test → coverage → format → static → pre-commit 全部通过才能交付。

## 贡献

详见 [CONTRIBUTING.md](CONTRIBUTING.md)。初次贡献可从 [`good first issue` 列表](https://github.com/byx-darwin/gitflow-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22)开始。
