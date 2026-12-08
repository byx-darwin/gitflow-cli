# gitflow-gitlab

[![Crates.io](https://img.shields.io/crates/v/gitflow-gitlab)](https://crates.io/crates/gitflow-gitlab)
[![Documentation](https://docs.rs/gitflow-gitlab/badge.svg)](https://docs.rs/gitflow-gitlab)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

GitLab platform implementation for [rgf](https://github.com/byx-darwin/gitflow-cli) — Issue, MR, Release, and Review providers via `glab` CLI.

## Overview

`gitflow-gitlab` provides GitLab-specific implementations of the core platform traits defined in `gitflow-core`. It uses the official [`glab`](https://gitlab.com/gitlab-org/cli) CLI under the hood for all GitLab API interactions.

## Features

- **Issue Provider**: Create, list, view, and manage GitLab Issues
- **MR Provider**: Create, review, and manage Merge Requests (GitLab's PRs)
- **Release Provider**: Create and manage GitLab Releases
- **Review Provider**: Submit and manage code reviews
- **Pipeline Provider**: Monitor GitLab CI/CD pipelines
- **Authentication**: Leverages `glab auth` for authentication
- **Async Support**: Full async/await support with Tokio

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
gitflow-gitlab = "0.8"
```

### Prerequisites

This crate requires the GitLab CLI (`glab`) to be installed and authenticated:

```bash
# Install glab CLI
brew install glab  # macOS
# See: https://gitlab.com/gitlab-org/cli for other platforms

# Authenticate
glab auth login
```

## Usage

### Creating a GitLab Provider

```rust
use rgf_gitlab::GitLabProvider;
use rgf_core::IssueProvider;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = GitLabProvider::new()?;

    // List open issues
    let issues = provider.list_issues("owner/repo", "open").await?;
    for issue in issues {
        println!("#{}: {}", issue.number, issue.title);
    }

    Ok(())
}
```

### Working with Issues

```rust
use rgf_gitlab::GitLabProvider;
use rgf_core::{IssueProvider, IssueState};

let provider = GitLabProvider::new()?;

// Create an issue
let issue = provider.create_issue(
    "owner/repo",
    "Bug report",
    "Description of the bug",
    &["bug", "priority::high"],
).await?;

// Update issue state
provider.update_issue_state(
    "owner/repo",
    issue.number,
    IssueState::Closed,
).await?;
```

### Working with Merge Requests

```rust
use rgf_gitlab::GitLabProvider;
use rgf_core::PrProvider;

let provider = GitLabProvider::new()?;

// Create a merge request
let mr = provider.create_pr(
    "owner/repo",
    "feature-branch",
    "main",
    "Add new feature",
    "Detailed description",
).await?;

// Merge MR
provider.merge_pr("owner/repo", mr.number).await?;
```

### Working with Pipelines

```rust
use rgf_gitlab::GitLabProvider;
use rgf_core::{PipelineProvider, PipelineStatus};

let provider = GitLabProvider::new()?;

// Get pipeline status
let pipeline = provider.get_pipeline("owner/repo", "main").await?;
println!("Pipeline status: {:?}", pipeline.status);
```

## Architecture

```
┌─────────────────────────────────────┐
│     gitflow-core (traits)       │
│  IssueProvider, PrProvider, etc.    │
└──────────────────┬──────────────────┘
                   │ implements
                   ▼
┌─────────────────────────────────────┐
│    gitflow-gitlab (this crate)  │
│      GitLabProvider                 │
└──────────────────┬──────────────────┘
                   │ uses
                   ▼
┌─────────────────────────────────────┐
│        glab CLI (GitLab API)        │
└─────────────────────────────────────┘
```

## Error Handling

All operations return `Result<T, rgf_core::Error>`:

```rust
use rgf_gitlab::GitLabProvider;
use rgf_core::Error;

let provider = GitLabProvider::new()?;
match provider.list_issues("owner/repo", "open").await {
    Ok(issues) => { /* handle issues */ },
    Err(Error::NotFound) => { /* project not found */ },
    Err(Error::Auth) => { /* authentication failed */ },
    Err(e) => { /* other error */ },
}
```

## Environment Variables

- `GITLAB_TOKEN` — GitLab authentication token (optional if `glab auth login` was used)
- `GITLAB_HOST` — GitLab self-hosted instance hostname (optional, defaults to gitlab.com)

## Ecosystem

This crate is part of the rgf workspace:

- [gitflow-core](https://crates.io/crates/gitflow-core) — Core types and traits
- [gitflow-github](https://crates.io/crates/gitflow-github) — GitHub platform implementation
- **gitflow-gitlab** (this crate) — GitLab platform implementation
- [gitflow-gitcode](https://crates.io/crates/gitflow-gitcode) — GitCode platform implementation
- [rgf](https://crates.io/crates/gitflow-cli) — CLI application

## Documentation

- [API Documentation](https://docs.rs/gitflow-gitlab)
- [Main Project](https://github.com/byx-darwin/gitflow-cli)
- [GitLab CLI Documentation](https://gitlab.com/gitlab-org/cli/-/tree/main/docs)

## Contributing

Contributions are welcome! Please see the [main repository](https://github.com/byx-darwin/gitflow-cli) for contribution guidelines.

## License

Licensed under the MIT License. See [LICENSE](https://github.com/byx-darwin/gitflow-cli/blob/main/LICENSE) for details.
