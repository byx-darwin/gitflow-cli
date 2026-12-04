# 兼容性矩阵

> 自动生成，请勿手动编辑。数据源：`crates/core/resources/compatibility-matrix.json`
> 更新时间：2026-12-04 · rgf v2.1.0

| 平台 | CLI 工具 | 最低版本 | 已测试版本 | 功能覆盖 |
|------|---------|---------|-----------|--------|
| GitHub | `gh` | ≥ 2.0.0 | 2.97.0, 2.98.0, 2.101.0, 2.106.1 | auth ✅ issue ✅ label ✅ milestone ✅ pipeline ✅ pr ✅ release ✅ review ✅ |
| GitLab | `glab` | ≥ 1.30.0 | 1.111.0, 1.112.0, 1.113.0, 1.114.0, 1.115.0, 1.118.0, 1.119.0, 1.135.0 | auth ✅ issue ✅ label ✅ milestone ✅ pipeline ✅ pr ✅ release ✅ review ✅ |
| GitCode | `gitcode` | ≥ 0.6.0 | 0.6.1, 0.8.0, 0.10.3, 0.11.1, 0.19.0 | auth ✅ issue ✅ label ✅ milestone ✅ pipeline ✅ pr ✅ release ✅ review ✅ |

GitCode Actions 的状态、报告、任务与日志已用 AtomGit CLI 0.19.0 验证。旧版 CLI 的基础命令仍以矩阵所列最低版本为准。

### GitCode 真实接口验收

GitHub Actions 的认证场景读取 `E2E_GITCODE_TOKEN` secret 和
`E2E_TEST_REPO_GITCODE` 仓库变量。以 NexaTrade 为验收仓库时，默认读取 PR
#4 和 Release `v0.1.0-test-issue368`。其他仓库可通过
`E2E_GITCODE_SMOKE_PR` 和 `E2E_GITCODE_SMOKE_RELEASE` 设置等效样本。
Actions 从验收仓库中已有的成功运行读取任务。`E2E_GITCODE_ACTIONS_BRANCH`
默认使用 `main`，NexaTrade 使用 `codex/rgf-gitcode-e2e-base`。
任务日志 ZIP 有独立用例。在能够访问下载接口的 Runner 上设置
`E2E_GITCODE_CHECK_ACTIONS_LOGS=true` 可执行该用例。GitHub 托管 Runner
实测调用官方 CLI 下载返回 HTTP 418，默认会在摘要中标出日志用例跳过。
CI 通过验收仓库至少两条 Issue 验证限额和截断提示。可选变量
`E2E_GITCODE_PAGINATION_REPO` 支持用令牌可访问且超过 100 条 Issue 的仓库验证跨页。
CI 只读取资源，缺少认证配置时会在运行摘要中显示跳过。

GitCode 适配器提供普通 PR 合并。排队合并、清除 Issue 里程碑目前没有对应的 GitCode CLI 入口。
GitCode API 当前可能以 HTTP 405 拒绝删除 Release。遇到此限制时，rgf 会提供仓库 Release 网页地址。
