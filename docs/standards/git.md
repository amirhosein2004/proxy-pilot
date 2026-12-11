# Git & Release Standards

## 1. Branching Model (Trunk-Based)

- **`main` is the single long-lived branch** and must always stay green (CI passing).
- **Never push directly to `main`** unless the owner explicitly authorizes a direct push to `main`.
- All changes happen on **short-lived branches** created from `origin/main`, opened as a Pull Request to `main`, and merged via **squash merge** after CI passes.
- **Branch Cleanup:** Immediately after a PR is merged, delete the merged branch from **both remote (`origin`) and local** (`git branch -d <branch>` and `git push origin --delete <branch>`, or `gh pr merge --squash --delete-branch` + local cleanup), and prune stale remote-tracking refs (`git fetch --prune`).

## 2. Creating & Naming Branches

```bash
git fetch origin
git checkout -b <type>/<short-kebab-description> origin/main
```

- Format: `<type>/<short-kebab-description>` — lowercase ASCII, digits, and hyphens (`-`) only; use full descriptive words.
- Allowed prefixes: `feat/`, `fix/`, `docs/`, `refactor/`, `test/`, `ci/`, `chore/`.

## 3. Commit Messages

Use **Conventional Commits** (`<type>(<scope>): <imperative summary>`), e.g.:
- `feat(xray): add atomic outbound switcher`
- `fix(probe): classify HTTP 429 as geo-blocked`
- `docs(git): document release checklist`

## 4. Automated Releases (`release-please` + `release.yml`)

`proxy-pilot` uses Semantic Versioning (`vMAJOR.MINOR.PATCH`) managed automatically by `.github/workflows/release-please.yml`:

1. **Do NOT manually bump `Cargo.toml` / `CHANGELOG.md`, create `v*` tags, or run `gh release create`** unless explicitly instructed by the owner.
2. Merge your feature/fix PR (with a Conventional Commit title such as `feat(...): ...` or `fix(...): ...`) into `main` after CI passes.
3. `release-please` automatically opens (or updates) a **Release PR** (`chore(main): release X.Y.Z`) on `main`.
4. When the owner approves and merges that **Release PR**, GitHub Actions automatically:
   - creates the `vX.Y.Z` tag and GitHub Release,
   - runs `.github/workflows/release.yml` (with `secrets: inherit`) to build and upload all 5 platform binaries (`linux-amd64`, `linux-arm64`, `macos-amd64`, `macos-arm64`, `windows-amd64`) + `.sha256` checksums,
   - publishes the new version to `crates.io` (and `docs.rs`).
5. **Immutable Tags:** Never move, delete, or re-create a pushed `v*` tag.

## 5. Git Authorization

- Never run `git commit`, `git push`, `git merge`, `git tag`, or open a PR without explicit owner authorization for that specific action.
- Preserve unrelated staged, unstaged, and untracked files; commit only in-scope files.
