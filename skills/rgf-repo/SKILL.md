---
name: rgf-repo
description: Explain the availability of planned repository management commands and direct users to supported repository operations.
---

> **[PLANNED]** The `rgf repo` command group is tracked in [issue #179](https://github.com/byx-darwin/gitflow-cli/issues/179).

# Repository management

## When to Use

Use this entry for questions about repository management support. Check `rgf --help` on the installed version. If the group is absent, use the following routes.

| Request | Available route |
|---------|-----------------|
| Clone | Run `git clone <confirmed-url>` into the selected directory. |
| Inspect the checkout | Use `git remote -v` locally, taking care to redact access-bearing URLs in reports. |
| List repositories or view platform statistics | Open the repository or organization page on the detected GitHub, GitLab or GitCode host. |
| Create a repository or synchronize a fork | Use the selected platform's repository UI. Verify the destination, visibility or upstream before confirming the write. |

Report what the selected tool or platform actually completed.

## When NOT to Use

For an introduction to an existing checkout, load `rgf-repo-onboarding`. For PR operations, load `rgf-pr`.
