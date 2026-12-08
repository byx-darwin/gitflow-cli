# Language Detection

Detect project language(s) by scanning marker files at root and in sub-directories.

## Detection Scope

Scan marker files in the root and up to **3 directory levels below** it. This catches:
- Root-level projects (`Cargo.toml`, `go.mod`, etc.)
- Monorepo sub-projects (`apps/*/package.json`, `services/*/Cargo.toml`)
- Workspace member detection
- Nested workspace configurations (`go.work`, `settings.gradle`)

## Detection Rules

Check these marker files at each scanned level:

| Marker File | Language | Reference |
|-------------|----------|-----------|
| `Cargo.toml` | Rust | `references/rust.md` |
| `go.mod` / `go.work` | Go | `references/go.md` |
| `pom.xml` | Java (Maven) | `references/java.md` |
| `build.gradle` / `build.gradle.kts` | Java (Gradle) | `references/java.md` |
| `pyproject.toml` | Python | `references/python.md` |
| `setup.py` / `setup.cfg` | Python | `references/python.md` |
| `package.json` | Node.js / TypeScript | `references/node.md` |
| `Gemfile` | Ruby | `references/ruby.md` |

## Detection Command

```bash
# Scan marker files in the root and up to three nested directories.
find . -maxdepth 4 \
  \( -type d \( -name node_modules -o -name target -o -name .git \
     -o -name vendor -o -name dist -o -name build -o -name .cache \
     -o -name .turbo -o -name .worktree -o -name .venv -o -name venv \
     -o -name __pycache__ -o -name .gradle \) -prune \) -o \
  \( -type f \( \
  -name "Cargo.toml" -o \
  -name "go.mod" -o \
  -name "go.work" -o \
  -name "pom.xml" -o \
  -name "build.gradle" -o \
  -name "build.gradle.kts" -o \
  -name "settings.gradle" -o \
  -name "pyproject.toml" -o \
  -name "setup.py" -o \
  -name "setup.cfg" -o \
  -name "package.json" -o \
  -name "settings.gradle.kts" -o \
  -name "Gemfile" \
  \) -print \)
```

## Single-Language Project

If only one language is detected (possibly in multiple directories):

1. Load the matching `references/<lang>.md`
2. Run gates for that language across all detected directories
3. For Rust workspaces: a single `cargo build/test/...` at root covers all members

## Multi-Language Project

If multiple languages are detected:

1. **Present a summary** to the user:

```
Detected languages:
  1. Rust       → ./ (workspace root + crates/* + apps/server)
  2. Node.js    → ./apps/desktop/ (bun runtime)

Which to check? [1/2/all]
```

2. User selects:
   - **Single language** → load that reference, run gates
   - **all** → run each language's gates independently
3. Each language runs independently — one failure does NOT block others
4. Generate **aggregate report** at the end

The aggregate quality report template lives only in `rgf-quality/SKILL.md`.

## Runtime Detection (Node.js)

Use the lockfile precedence in `rgf-quality/references/profiles/node.md`.

## Exclusion Rules

Use the directory exclusions in the Detection Command above. It prunes those
directories before descending, so markers in generated or vendored trees do
not become projects.

## Workspace Detection

After detecting marker files, check for workspace configurations:

### Workspace Marker Files

| Marker | Workspace Type | Execution Strategy |
|--------|----------------|-------------------|
| `go.work` | Go workspace | Run module-scoped gates in each module declared by this workspace |
| `Cargo.toml` with `[workspace]` | Rust workspace | Run `cargo build/test` at root (covers all crates) |
| `settings.gradle` / `settings.gradle.kts` | Gradle multi-project | Run `./gradlew build` at root (covers all subprojects) |
| `package.json` with `"workspaces"` | npm/yarn/pnpm workspace | Run gates in each workspace package independently |

### Workspace Detection Commands

```bash
# Detect Go workspace
[ -f "go.work" ] && echo "WORKSPACE: Go workspace detected (go.work)"

# Detect Rust workspace
grep -q "^\[workspace\]" Cargo.toml 2>/dev/null && echo "WORKSPACE: Rust workspace detected"

# Detect Gradle multi-project
[ -f "settings.gradle" ] || [ -f "settings.gradle.kts" ] && echo "WORKSPACE: Gradle multi-project detected"

# Detect npm/yarn workspace
grep -q "\"workspaces\"" package.json 2>/dev/null && echo "WORKSPACE: npm/yarn workspace detected"
```

### Workspace-Aware Execution

- **Rust workspace:** Single `cargo build/test/clippy` at root covers all members
- **Go workspace:** Use the member directories selected by `go.work`, including the root only when declared. Use the example below for module-scoped gates.
- **Gradle multi-project:** Single `./gradlew build` at root covers all subprojects
- **npm/yarn workspace:** Run gates in each workspace package independently (one failure does NOT block others)

### Go workspace members

From the directory containing the detected `go.work`, list its main module
directories. The workspace root can have no `go.mod`; evaluating `./...` there
can fail, and evaluating it in a root module does not include nested modules.
Run build, test, coverage and analysis in each member directory. Run repository
hooks once at the repository root. Record each member's status in the aggregate
report, even when another member fails.

This Bash example runs the test gate for all declared modules. Apply the same
directory selection to the other module-scoped gates; mark the remaining gates
of a failed member as skipped under the fast-fail rule.

```bash
(
  export GOWORK="$PWD/go.work"
  modules=$(go list -m -f '{{.Dir}}') || exit 1
  if [ -z "$modules" ]; then
    echo "Go workspace declares no modules" >&2
    exit 1
  fi
  failures=0
  while IFS= read -r module_dir; do
    if (cd "$module_dir" && go test -race -count=1 ./...) </dev/null; then
      printf 'PASS %s\n' "$module_dir"
    else
      printf 'FAIL %s\n' "$module_dir"
      failures=$((failures + 1))
    fi
  done <<< "$modules"
  printf 'Failed modules: %d\n' "$failures"
  [ "$failures" -eq 0 ]
)
```

## Project Tree Output

Before running gates, output a visual tree showing detected languages:

```
Project Structure:
.
├── Cargo.toml (workspace root)
├── crates/
│   ├── core/Cargo.toml
│   ├── cli/Cargo.toml
│   └── github/Cargo.toml
├── apps/
│   └── desktop/
│       └── package.json (Node.js, bun)
└── services/
    └── api/
        └── go.mod (Go)

Detected:
  1. Rust (workspace) → ./ (3 crates)
  2. Node.js (bun) → ./apps/desktop/
  3. Go → ./services/api/

Which to check? [1/2/3/all]
```

### Tree Generation

Use `tree` command or manual construction:

```bash
# If tree is installed
tree -L 3 -I 'node_modules|target|vendor|.git' --prune

# Otherwise, format the captured marker paths from Detection Command above.
```

## No Marker File (Generic)

If no marker file is found anywhere:

1. Check for `.pre-commit-config.yaml` at root → run `pre-commit run --all-files` only
2. If no pre-commit config → report "No project detected, no quality gates to run"
