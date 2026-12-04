# Contributing to rgf

感谢您对 rgf 的关注！本项目是一个多平台 Git 锻造 CLI 工具，统一 GitHub、GitLab 和 GitCode 的操作接口。

## 开发环境搭建

### 必需工具

- **Rust 工具链**：参见 `rust-toolchain.toml`
- **原生 CLI**（按需安装）：
  - GitHub 平台：`gh` CLI（v2.0.0+）
  - GitLab 平台：`glab` CLI（v1.30.0+）
  - GitCode 平台：`gitcode` CLI（v0.6.0+）

### 安装开发工具

```bash
make install-tools
```

这会安装：
- `cargo-deny` — 许可证和依赖审计
- `cargo-audit` — 安全漏洞扫描
- `cargo-nextest` — 更快的测试运行器
- `cargo-vet` — 供应链审查
- `cargo-cyclonedx` — SBOM 生成
- `pre-commit` — Git pre-commit 钩子

### IDE 配置

推荐使用 VS Code + `rust-analyzer` 插件。项目根目录的 `rust-toolchain.toml` 会自动选择正确的工具链版本。

## 代码规范

项目遵循严格的 Rust 2024 规范，详见 `CLAUDE.md`。核心规则：

- **禁止 `unwrap()` / `expect()`**：所有错误必须通过 `Result<T>` 传播
- **公共 API 必须文档化**：所有 `pub` 项需包含文档注释
- **TDD（测试驱动开发）**：先写测试 → 确认失败 → 写实现 → 重构
- **Conventional Commits**：`feat:` / `fix:` / `docs:` / `chore:` / `test:` / `refactor:`
- **`#![forbid(unsafe_code)]`**：所有 crate 禁止 unsafe 代码
- **Clippy pedantic**：`cargo clippy --all-targets --all-features -- -D warnings -W clippy::pedantic` 必须无警告

## TDD 开发循环

```
RED   → 编写一个描述预期行为的失败测试
GREEN → 编写最简代码使测试通过
REFACTOR → 清理代码，保持测试绿色
```

```bash
# 开发时使用 watch 模式
make test-watch

# 提交前运行完整检查
make lint
make test
```

## 项目结构

```
rgf/
├── apps/cli/          # CLI 二进制（clap + miette）
├── crates/
│   ├── core/          # 领域类型 + trait 抽象
│   ├── github/        # GitHub provider（调用 gh CLI）
│   ├── gitlab/        # GitLab provider（调用 glab CLI）
│   └── gitcode/       # GitCode provider（调用 gitcode CLI）
├── skills/            # Superpowers Skills（26 个）
├── specs/             # 设计规格文档
├── docs/              # 项目文档
└── scripts/           # 辅助脚本
```

## PR 提交流程

1. **创建 Issue**：在 GitHub Issues 中描述需求或 Bug
2. **创建分支**：`git checkout -b feat/my-feature`
3. **开发**：遵循 TDD 循环，保持提交原子化
4. **自检**：运行 `make lint && make test`
5. **推送**：`git push origin feat/my-feature`
6. **创建 PR**：使用 `rgf pr create` 或 GitHub Web UI
7. **代码审查**：等待审查，根据反馈修改
8. **合并**：审查通过后合并到 `main`

### PR 检查清单

提交 PR 前请确认:

- [ ] `cargo build` 编译通过
- [ ] `cargo test` 所有测试通过
- [ ] `cargo clippy --all-targets --all-features -- -D warnings -W clippy::pedantic` 无警告
- [ ] `cargo fmt` 格式正确
- [ ] `cargo deny check` 依赖审计通过
- [ ] `cargo audit` 无安全漏洞
- [ ] 新增功能包含对应测试(success + failure 路径)
- [ ] 公共 API 有文档注释(含 `# Errors` / `# Panics` 适用时)

### 审查标准

- **正确性**:实现是否符合需求,边界条件是否覆盖
- **测试覆盖**:是否有足够的单元测试和集成测试
- **代码质量**:是否符合 SOLID/DRY/KISS,错误处理是否合理
- **性能**:是否存在不必要的克隆/分配(尤其热路径)
- **安全性**:外部输入是否校验,是否有 path traversal/SSRF 风险

## Issue 标签说明

| 标签 | 用途 |
|------|------|
| `bug` | 缺陷报告 |
| `enhancement` | 功能增强 |
| `docs` | 文档相关 |
| `phase-1` ~ `phase-5` | 开发阶段 |
| `triage:done` | 已分类 |

## Release 流程

发布由维护者通过 `make release` 自动完成，包括：
1. `cargo release tag` — 打版本标签
2. `git cliff` — 生成 CHANGELOG
3. GitHub Release workflow — 自动构建并上传二进制

## Skill 文档规范

新增或修改 skill 时,遵循 `CLAUDE.md` 中的语言约定:

- **`description:` 字段使用英中双语**(支持中英文触发匹配)
- **叙述性正文统一使用英文**
- **`When to Use` / 触发词表格保留中文触发词列**
- **代码块、命令、工具名、路径保持原文不动**

## 获取帮助

- 查阅 `CLAUDE.md` 了解完整的代码规范
- 查阅 `specs/` 了解设计决策
- 使用 `rgf issue create` 提交问题

## Issue 运营承诺

### 分流时效

- **48 小时内**完成新 Issue 初审（分类、标签、优先级评估）
- 紧急 Bug（影响核心功能）：**24 小时内**响应

### 标签体系

| 标签 | 含义 |
|------|------|
| `triage:needed` | 新提交，待分类 |
| `triage:done` | 已完成分类 |
| `priority:high` | 高优先级 |
| `priority:medium` | 中优先级 |
| `priority:low` | 低优先级 |
| `good first issue` | 适合新手贡献者 |

### 贡献指南

欢迎外部贡献！请选择标记为 `good first issue` 的任务作为起点。
可在此查看当前所有 [`good first issue` 列表](https://github.com/byx-darwin/gitflow-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22)。
开发环境搭建请参照上方「安装开发工具」章节。
