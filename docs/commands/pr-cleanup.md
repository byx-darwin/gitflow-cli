# rgf pr cleanup

Safely clean up branches and worktrees after PR merge.

## Synopsis

```bash
rgf pr cleanup <NUMBER>... [OPTIONS]
rgf pr cleanup --merged [OPTIONS]
rgf pr cleanup --closed [OPTIONS]
```

## Description

The `cleanup` command safely removes branches and worktrees associated with merged or closed pull requests. It performs safety checks to prevent accidental deletion of protected branches or the current branch.

This command is particularly useful in worktree-based workflows where `gh pr merge --delete-branch` fails because the branch is checked out in a worktree.

## Arguments

`<NUMBER>...`
: One or more PR numbers to clean up. Mutually exclusive with `--merged` and `--closed`.

## Options

`--worktree <PATH>`
: Remove the specified worktree path after cleanup.

`--remote`
: Delete remote branches (default: true).

`--local`
: Delete local branches (default: true).

`--force`
: Force cleanup of unmerged branches. Bypasses PR state check but not protected branch check.

`--dry-run`
: Show what would be done without actually deleting anything.

`--yes`, `-y`
: Skip interactive confirmation.

`--merged`
: Clean up all merged PRs. Mutually exclusive with `<NUMBER>...`.

`--closed`
: Clean up all closed PRs. Mutually exclusive with `<NUMBER>...`.

## Safety Checks

The command performs the following safety checks before deletion:

1. **PR State**: Only allows cleanup of merged or closed PRs (unless `--force` is used)
2. **Protected Branches**: Refuses to delete protected branches (main, master, dev, develop, release/*)
3. **Current Branch**: Refuses to delete the currently checked-out branch

These checks cannot be bypassed except for the PR state check (using `--force`).

## Worktree Handling

Run cleanup from a checkout of another branch. Pass the linked worktree root
with `--worktree` to remove it. Cleanup verifies its repository, branch and
working state before removing it, then deletes the local and remote branches.
Git refuses to remove a dirty or locked worktree. An omitted worktree is preserved.

## Examples

### Clean up a single PR

```bash
rgf pr cleanup 172
```

Deletes both remote and local branches for PR #172 after confirming it's merged/closed.

### Clean up multiple PRs

```bash
rgf pr cleanup 172 173 174
```

Cleans up branches for PRs #172, #173, and #174.

### Clean up with worktree removal

```bash
rgf pr cleanup 172 --worktree .claude/worktrees/feat-172
```

Deletes branches and removes the specified worktree directory.

### Preview without deleting

```bash
rgf pr cleanup 172 --dry-run
```

Shows what would be deleted without actually deleting anything.

### Force cleanup of unmerged branch

```bash
rgf pr cleanup 172 --force
```

Deletes the branch even if the PR is not merged/closed. Still respects protected branch rules.

### Clean up all merged PRs

```bash
rgf pr cleanup --merged
```

Finds all merged PRs and cleans up their branches.

### Clean up all closed PRs

```bash
rgf pr cleanup --closed
```

Finds all closed PRs and cleans up their branches.

### Skip confirmation for scripting

```bash
rgf pr cleanup 172 --yes
```

Skips the interactive confirmation prompt.

## Exit Status

Returns 0 on success, non-zero on failure.

## See Also

- `rgf pr merge` - Merge a pull request
- `rgf pr view` - View pull request details
- `git worktree` - Git worktree management

## Notes

- The command uses the platform's PR API (GitHub/GitLab/GitCode) to fetch PR state
- Remote branch deletion may fail if the branch doesn't exist; this is treated as a warning, not an error
- Batch operations continue on individual failures and report results at the end
- Protected branch detection is currently local only (main, master, dev, develop, release/*); remote branch protection rules are not yet checked
