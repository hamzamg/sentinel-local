# Git hooks (Lefthook)

Sentinel Local uses [Lefthook](https://lefthook.dev/) for local Git checks. The
hooks are a fast feedback loop before a commit or push. They do **not** replace
the full quality gate:

- `scripts/validation/Invoke-QualityGate.ps1`
- `.github/workflows/ci.yml`

The configuration lives in `lefthook.yml` at the repository root. It sets
`assert_lefthook_installed: true`, so a missing Lefthook binary fails the hook
with an actionable message instead of silently skipping the checks.

## Why this configuration differs from the common example

The frequently copied Lefthook example assumes a single `package.json` at the
root and Rust inside `src-tauri/`. This repository is laid out differently:

| Fact | Consequence |
|---|---|
| The Cargo workspace root is the repository root. | Cargo jobs run from the root, without `root: "src-tauri/"`. |
| The frontend package is `apps/desktop`. | Frontend jobs use `root: apps/desktop`, so `bunx` resolves the local Biome/TypeScript binaries. |
| Biome only includes `apps/desktop/src/**/*.{ts,tsx}` and `vite.config.ts`. | The Biome globs match exactly that scope; files outside it are intentionally not formatted by the hook. |
| CI uses `cargo clippy --workspace --all-targets` and `cargo test --workspace`. | The hook uses the same commands so local and CI results agree. |
| `CONTRIBUTING.md` requires the file-size policy gate. | A fast `file-sizes` job runs before every commit that touches source files. |
| The commit-message check must work from Git for Windows. | A small Bun script replaces the `head`/`grep` shell snippet for predictable Windows behavior and clearer errors. |
| Clippy and workspace tests are slow on a cold cache. | They run on `pre-push`, not `pre-commit`, so commits stay fast. |

The generic example's `pre-commit` used `parallel: true`. Here the
`pre-commit` jobs are sequential so that the file-size gate sees the formatted
output, not a half-written file. `pre-push` still runs independent frontend
jobs in parallel and pipes the Cargo jobs.

## Installation

`lefthook` is a dev dependency of `apps/desktop`. The normal setup installs the
Git hooks automatically through the package postinstall script:

```powershell
cd apps/desktop
bun install
```

If the hooks are missing (for example after moving the repository), reinstall
them from the frontend package:

```powershell
cd apps/desktop
bunx lefthook install
bunx lefthook check-install
bunx lefthook validate
```

`lefthook check-install` prints nothing and exits `0` when the hooks are in
place. Exit code `1` means the hooks are missing or out of sync; run
`bunx lefthook install`. `lefthook validate` prints `All good` for a valid
configuration. Editing `lefthook.yml` does not require reinstalling, but run
`bunx lefthook install` once if `check-install` reports a stale checksum.

Lefthook stops if Git's `core.hooksPath` points somewhere else. Unset it
deliberately before installing:

```powershell
git config --unset-all --local core.hooksPath
git config --unset-all --global core.hooksPath
```

Use `lefthook install --reset-hooks-path` or `--force` only when that is the
intended change.

A standalone Lefthook installation also works. Install it with Winget, then
run `lefthook install` from the repository root:

```powershell
winget install evilmartians.lefthook
lefthook install
```

## Hooks

### `pre-commit`: staged files only

| Job | Working directory | Files | Command |
|---|---|---|---|
| `biome-check` | `apps/desktop` | Staged `src/**/*.{ts,tsx}` and `vite.config.ts` | `bunx biome check --write --no-errors-on-unmatched {staged_files}` |
| `rust-format` | repository root | Staged `*.rs` files | `cargo fmt -- {staged_files}` |
| `file-sizes` | repository root | Staged source/script/config files | `bun scripts/validation/check-file-sizes.mjs` |

`stage_fixed: true` re-stages formatter changes, so the commit contains the
formatted version of each staged file.

The file-size job runs only when a relevant file is staged, but the script
checks every tracked source file. That matches the policy in
`CONTRIBUTING.md`: a staged change must not leave the repository over the hard
limit.

### `commit-msg`: Conventional Commits

The hook calls `scripts/validation/check-commit-message.mjs` with the commit
message file:

```text
<type>(<scope>)!: <description>
```

- `type` is one of `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`,
  `build`, `ci`, `chore`, `revert`.
- `scope` is optional and may contain letters, digits, `.`, `_`, `/` and `-`.
- `!` is optional and marks a breaking change.
- The description after `: ` must be non-empty.
- Only the first non-comment line is validated; the body and footers are free
  form.

Valid examples:

```text
feat: add read-only network snapshot collector
fix: preserve open alert evidence during retention
fix(windows): harden unsafe FFI boundaries
docs(git-hooks): document local checks
refactor(storage)!: replace the legacy migration path
```

Invalid examples:

```text
added a collector                 # missing type
Fix: harden FFI                   # type must be lowercase
feat add a collector              # missing colon and space
feat(): add a collector           # empty scope
wip: temporary changes            # unsupported type
```

Merge commits, GitHub-style `Revert "..."` commits and Git autosquash subjects
(`fixup!`, `squash!`, `amend!`) are accepted. Autosquash subjects must still
contain a conventional message after the prefix.

### `pre-push`: CI-equivalent checks

| Job | Working directory | Command |
|---|---|---|
| `frontend-lint` | `apps/desktop` | `bunx biome check .` |
| `frontend-typecheck` | `apps/desktop` | `bunx tsc --noEmit` |
| `frontend-tests` | `apps/desktop` | `bun run test` |
| `rust-format-check` | repository root | `cargo fmt --all --check` |
| `rust-clippy` | repository root | `cargo clippy --workspace --all-targets -- -D warnings` |
| `rust-tests` | repository root | `cargo test --workspace` |

The frontend jobs run in parallel. The Rust jobs are a piped group so Cargo does
not fight over the same target directory. The Rust group, the frontend lint,
typecheck and tests are themselves independent, so the hook runs them
concurrently.

Lefthook filters these jobs by the files being pushed. If the branch has no
upstream yet, its push-file detection falls back to all tracked files, so the
checks still run.

E2E tests, the production build, dependency audits and release signing are not
part of the push hook. Run the full quality gate or CI for those:

```powershell
powershell -File scripts/validation/Invoke-QualityGate.ps1
```

## Manual runs

Run the hooks from `apps/desktop`, where the local Lefthook binary is
installed:

```powershell
cd apps/desktop
bunx lefthook run pre-commit
bunx lefthook run pre-push
bunx lefthook run commit-msg .git/COMMIT_EDITMSG
```

Lefthook runs jobs from the repository root unless a job sets `root`. The
`commit-msg` example therefore uses the path relative to the root.

Run one job while debugging:

```powershell
bunx lefthook run pre-push --job frontend-typecheck
bunx lefthook run pre-push --job rust
```

When there are no staged files, `pre-commit` skips every job. Use a real staged
change or `--all-files` to exercise the formatters; `--all-files` can rewrite
and stage a large part of the repository, so prefer a temporary probe file.

## Bypassing the hooks

Hooks are local tooling. CI and the quality gate remain authoritative, so do
not use a bypass to merge a known failure.

```powershell
# Git Bash / POSIX shell
LEFTHOOK=0 git commit -m "feat: emergency fix"

# PowerShell
$env:LEFTHOOK = "0"; git commit -m "feat: emergency fix"; Remove-Item Env:LEFTHOOK
```

`git commit --no-verify` and `git push --no-verify` also skip Git hooks. Both
forms should be exceptional and documented in the pull request when used.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `Can't find lefthook in PATH` | Run `bun install` in `apps/desktop`. The generated hook also searches `apps/desktop/node_modules`; reinstall the hooks if the repository moved. |
| Hooks do not run at all | Check `git config --get core.hooksPath`. It must be empty or point to `.git/hooks`. Run `bunx lefthook install`. |
| `bunx` or `bun` is not found | Bun is not on `PATH` for the terminal or Git GUI client. Install Bun and reopen the client. |
| Biome reports no files processed | The staged file is outside `apps/desktop/src` or `vite.config.ts`; that is the configured Biome scope. |
| Cargo cannot find a manifest | Do not add `root: apps/desktop/src-tauri`. The Cargo workspace root is the repository root. |
| The first Rust hook run is slow | Cargo is compiling the workspace. Later runs reuse the target directory. |
| Local hooks pass but CI fails | The hook is a fast subset. Run the quality gate; E2E, build and audits only run there and in CI. |

## Mapping to CI

| Hook job | CI step |
|---|---|
| `biome-check`, `frontend-lint` | Frontend format and lint |
| `frontend-typecheck` | Frontend production build (`tsc --noEmit`) |
| `frontend-tests` | Frontend unit tests |
| `rust-format`, `rust-format-check` | Rust formatting |
| `rust-clippy` | Rust lint |
| `rust-tests` | Rust tests |
| `file-sizes` | File size policy |
| `conventional-commit` | Not enforced by CI; it protects the commit history only |

## Verification record

Verified on 2026-11-25 with Lefthook 2.2.3:

- `bunx lefthook validate` reported `All good`.
- A staged TypeScript/Rust probe was formatted by `pre-commit`, and the fixed
  files were re-staged.
- `commit-msg` accepted `feat(git-hooks): ...` and rejected `wip: ...`.
- The full `pre-push` hook passed Biome, TypeScript, 13 frontend tests,
  rustfmt, workspace Clippy and all Rust workspace tests.
