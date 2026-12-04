# rgf

[![Crates.io](https://img.shields.io/crates/v/gitflow-cli)](https://crates.io/crates/gitflow-cli)
[![Documentation](https://docs.rs/gitflow-cli/badge.svg)](https://docs.rs/gitflow-cli)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![CI](https://img.shields.io/github/actions/workflow/status/byx-darwin/gitflow-cli/ci.yml?branch=main)](https://github.com/byx-darwin/gitflow-cli/actions)

Cross-platform Git engineering workflow orchestration tool — manage Issues, PRs, Releases, and CI/CD pipelines across GitHub, GitLab, and GitCode from a unified CLI.

## Overview

`rgf` is a powerful command-line tool that provides a unified interface for managing Git hosting platforms. Whether you're working with GitHub, GitLab, or GitCode, `rgf` offers consistent commands for issue tracking, pull requests, releases, and more.

## Features

- **Multi-Platform Support**: GitHub, GitLab, and GitCode with a single CLI
- **Issue Management**: Create, list, view, and manage issues
- **Pull Requests**: Create, review, merge, and manage PRs/MRs
- **Release Management**: Create releases with auto-generated changelogs
- **Code Reviews**: Submit and manage code reviews
- **Pipeline Monitoring**: Check CI/CD pipeline status
- **Authentication Checking**: Verify platform authentication status
- **Shell Completions**: Auto-completion for bash, zsh, and fish
- **JSON Output**: Machine-readable output for scripting

## Installation

### From crates.io

```bash
cargo install gitflow-cli
```

### From GitHub Releases

Download pre-built binaries from the [releases page](https://github.com/byx-darwin/gitflow-cli/releases):

```bash
# macOS (Apple Silicon)
curl -LO https://github.com/byx-darwin/gitflow-cli/releases/latest/download/rgf-aarch64-apple-darwin.tar.gz
tar -xzf rgf-aarch64-apple-darwin.tar.gz
sudo mv rgf /usr/local/bin/

# macOS (Intel)
curl -LO https://github.com/byx-darwin/gitflow-cli/releases/latest/download/rgf-x86_64-apple-darwin.tar.gz
tar -xzf rgf-x86_64-apple-darwin.tar.gz
sudo mv rgf /usr/local/bin/

# Linux (x86_64)
curl -LO https://github.com/byx-darwin/gitflow-cli/releases/latest/download/rgf-x86_64-unknown-linux-gnu.tar.gz
tar -xzf rgf-x86_64-unknown-linux-gnu.tar.gz
sudo mv rgf /usr/local/bin/
```

### From Source

```bash
git clone https://github.com/byx-darwin/gitflow-cli.git
cd rgf
cargo build --release
cargo install --path apps/cli
```

## Quick Start

### Check Authentication

```bash
# Check if authenticated to platforms
rgf auth status
```

### Issue Management

```bash
# List open issues
rgf issue list --state open

# Create a new issue
rgf issue create --title "Bug report" --body "Description"

# View issue details
rgf issue view 42
```

### Pull Request Management

```bash
# List open PRs
rgf pr list --state open

# Create a new PR
rgf pr create --title "Feature" --body "Description" --source feature-branch --target main

# Review a PR
rgf pr review 42 --approve --comment "LGTM!"
```

### Release Management

```bash
# List releases
rgf release list

# Create a new release
rgf release create --tag v1.0.0 --name "Release v1.0.0" --notes "Release notes"
```

### Pipeline Status

```bash
# Check pipeline status
rgf pipeline status
```

## Commands

### `auth` — Authentication

```bash
rgf auth status              # Check authentication status
rgf auth login               # Login to platform
```

### `issue` — Issue Management

```bash
rgf issue list               # List issues
rgf issue create             # Create new issue
rgf issue view <number>      # View issue details
rgf issue update <number>    # Update issue
rgf issue close <number>     # Close issue
```

### `pr` — Pull Request Management

```bash
rgf pr list                  # List pull requests
rgf pr create                # Create new PR
rgf pr view <number>         # View PR details
rgf pr review <number>       # Review PR
rgf pr merge <number>        # Merge PR
```

### `release` — Release Management

```bash
rgf release list             # List releases
rgf release create           # Create new release
rgf release view <tag>       # View release details
rgf release upload <tag>     # Upload assets
```

### `review` — Code Review

```bash
rgf review list              # List reviews
rgf review submit            # Submit review
```

### `pipeline` — CI/CD Pipelines

```bash
rgf pipeline status          # Check pipeline status
```

### `completions` — Shell Completions

```bash
rgf completions --install    # Install shell completions
```

## Platform Support

| Feature | GitHub | GitLab | GitCode |
|---------|--------|--------|---------|
| Issues | ✅ | ✅ | ✅ |
| Pull Requests | ✅ | ✅ (MRs) | ✅ |
| Releases | ✅ | ✅ | ✅ |
| Reviews | ✅ | ✅ | ✅ |
| Pipelines | ✅ | ✅ | ✅ |
| Authentication | ✅ (gh) | ✅ (glab) | ✅ (gc) |

## Configuration

`rgf` uses platform-specific CLIs for authentication:

- **GitHub**: [`gh`](https://cli.github.com/) CLI
- **GitLab**: [`glab`](https://gitlab.com/gitlab-org/cli) CLI
- **GitCode**: [`gc`](https://gitcode.com) CLI

Install and authenticate with the appropriate CLI for your platform.

## Environment Variables

- `GITHUB_TOKEN` / `GH_TOKEN` — GitHub authentication token
- `GITLAB_TOKEN` — GitLab authentication token
- `GITCODE_TOKEN` — GitCode authentication token
- `GITFLOW_PLATFORM` — Force specific platform (github/gitlab/gitcode)

## Shell Completions

Auto-completion is available for bash, zsh, and fish:

```bash
# Install completions
rgf completions --install

# Or manually generate
rgf completions --shell bash > ~/.bash_completion.d/rgf
rgf completions --shell zsh > ~/.zsh/completions/_rgf
rgf completions --shell fish > ~/.config/fish/completions/rgf.fish
```

## JSON Output

Use `--json` flag for machine-readable output:

```bash
rgf issue list --json
rgf pr view 42 --json
```

## Architecture

```
┌─────────────────────────────────────────┐
│           rgf (CLI)             │
└──────────────────┬──────────────────────┘
                   │ uses
                   ▼
┌─────────────────────────────────────────┐
│         gitflow-core (traits)       │
└──────────────────┬──────────────────────┘
                   │ implementations
        ┌──────────┼──────────┐
        ▼          ▼          ▼
   ┌────────┐ ┌────────┐ ┌────────┐
   │ GitHub │ │ GitLab │ │GitCode │
   └────┬───┘ └────┬───┘ └────┬───┘
        │          │          │
        ▼          ▼          ▼
      gh CLI    glab CLI    gc CLI
```

## Ecosystem

This crate is part of the rgf workspace:

- [gitflow-core](https://crates.io/crates/gitflow-core) — Core types and traits
- [gitflow-github](https://crates.io/crates/gitflow-github) — GitHub platform implementation
- [gitflow-gitlab](https://crates.io/crates/gitflow-gitlab) — GitLab platform implementation
- [gitflow-gitcode](https://crates.io/crates/gitflow-gitcode) — GitCode platform implementation
- **rgf** (this crate) — CLI application

## Documentation

- [API Documentation](https://docs.rs/gitflow-cli)
- [Main Project](https://github.com/byx-darwin/gitflow-cli)
- [User Guide](https://github.com/byx-darwin/gitflow-cli#readme)

## Contributing

Contributions are welcome! Please see the [main repository](https://github.com/byx-darwin/gitflow-cli) for contribution guidelines.

## License

Licensed under the MIT License. See [LICENSE](https://github.com/byx-darwin/gitflow-cli/blob/main/LICENSE) for details.
