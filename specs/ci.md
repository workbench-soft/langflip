# CI on GitHub runners

## What it does for the person

Each code push to `main` runs Checks and builds a release beside them. A successful production build can publish to the updater independently of Checks.

## How it works: modules, files, data

- **Runners** Checks and the release build run on GitHub's `windows-latest`. Publish runs on `ubuntu-latest`.
- **Checks** `.github/workflows/checks.yml` runs lint, tests and macOS compilation on main and on PRs when branch checks are enabled. ShellCheck covers the current release scripts and pre-push hook.
- **Release build** `.github/workflows/release.yml` builds `Langflip-<version>-windows-x64.exe` and hands the exe and the tag to publish through the Actions cache.
- **Publish** the publisher runs after its own build succeeds. It verifies the tag, source commit and executable, and checks that the commit is still current before each publication write. One publish runs at a time.

## Limits

- **Docs only** changes limited to Markdown and `docs/` run the separate Docs workflow.
- **Token** the publish needs the `RELEASES_TOKEN` secret.

## Changes

## Update 2026-12-26: accessibility tests for each settings state (WBS-40)

- **Suites** `browser/*.test.ts` replace `browser/settings.ts`. Vitest runs each settings state on its own server and page, in light and dark, at 1280 px and 390 px.
- **Audit** `toBeAccessible()` of accessibility-checks 0.2.11 scans each state. The same step checks for sideways overflow and saves the screen and timings in `output/settings-browser`.
- **Gate** `mise run e2e` runs `wbs-a11y check browser browser` first, so a state without its accessibility test fails Checks.

## Update 2026-12-15: common E2E entry point

- **Checks** run `mise run check:core` and then `mise run e2e`. The local `mise run check` runs the same two tasks. The existing `settings-browser` task remains available and delegates to E2E. Settings browser checks use the compiled app and isolated configuration files; the native keyboard smoke remains separate.

## Update 2026-12-15: lookup benchmark checks

- **Checks** run the three ignored lookup benchmarks with one release-mode filter and one test thread. Previously the forward-layout filter also matched the reverse-layout test, which ran again in a separate command. All three benchmark assertions remain required; sequential execution avoids competing measurements.

## Update 2026-12-15: calendar versions

- **Version** the Windows build helper stamps both Cargo packages and their lock entries from the Sydney date and sequence, builds with the lockfile, verifies the executable version and restores the original files. Local installs use sequence zero; the Release workflow supplies its tag. The binary decodes Cargo's three-component version to the same four-component Android format. Windows file metadata and the application manifest identity use that same value.

## Update 2026-12-05: delayed callbacks respect current Checks

- **Problem** a delayed failure callback could cancel a healthy retry, and an old success callback could publish after newer Checks became pending or failed. The publisher also waited up to two minutes for a producer that could still be queued.
- **Controller** publication and cancellation use helpers from `github.workflow_sha`; source checkout, build cache and Checks queries remain bound to the original source SHA. Failed API output is discarded, successful Windows CRLF output is normalized, and exhausted requests remain failures.
- **Recovery** a successful publisher that wrote nothing may be selected again after Checks pass. A cancelled publisher is eligible only on its first run attempt with explicit evidence that it never received a runner or executed a step. Failed builds and publishers that actually started remain blocked.
- **Writes** every tag, release and retention mutation checks current Checks with the source repository token. A deferral before any write succeeds without publishing; a later deferral stays a failure so a partial publication is visible. Existing asset, tag and retention behavior stays in place.
- **Duplicates** the existing source-tag completion check runs before cache retrieval, so an already completed release does not depend on a retained build cache. Missing completion evidence still requires the cached payload.
- **Proof** `release-gate-checks.yml` runs actual shell and Git fixtures with Node 24.22.2 and jq 1.8.2 on trusted PRs and main. Existing full Checks still run independently.

## Update 2026-10-30: heavy builds on the heavy runners

- **Why** the PC runs 8 runners, and each Gradle, Cargo or Tauri build takes every core. 8 such builds at once crawled: the keeppad release took 50 minutes where a build alone takes 10. The first 2 runners now carry the `heavy` label (workbench-soft/local-ci), so at most 2 such builds share the PC.
- **Workflows** `checks.yml` and `release.yml` ask for `runs-on: [self-hosted, heavy]`. Lint, test and bundle jobs stay on `local`.
- **Docs** `CHANGELOG.md`.

## Update 2026-11-09: week review

- **Why** the parallel release change left stale comments, a bash copy of the guard script with mode 100644, and agent rules pasted into README and docs.
- **Changes** `release.yml` reads like the `repo-ci` template, `wait-for-checks.sh` is the template script with its run bit, and the pasted sections and the keystore line go.
- **Checks** `mise run lint` and `mise run check`.

## Update 2026-11-10: docs follow the release gate

- **Why** the repo went public and moved to GitHub runners, and Release now builds beside Checks through `release-gate.sh`. The top of this spec still described the PC runners and `wait-for-checks.sh`.
- **Changes** the top of this spec and the README describe the current shape. A stray comment in the `on:` block of `release.yml` goes.

## Update 2026-11-10: a docs push builds no release

- **Why** Checks skip a push of Markdown or docs, but Release still built and waited for a Checks run that is missing.
- **Change** the push trigger of `release.yml` takes the same paths as Checks. `release-gate.sh` comes from the repo-ci template again.

## Update 2026-11-12: a faster release build

- **Why** each release built every crate from scratch on a fresh GitHub runner. The run of 2026-11-11 (42961878209) took 3 min 36 s: the cargo build 2 min 5 s, the mise setup 37 s with every lint tool, the checkout 7 s, the publish 16 s.
- **Rust cache** the build restores the compiled crates through `Swatinem/rust-cache` under the key `release`, as Checks do. A change that leaves `Cargo.lock` alone builds only the two Langflip crates.
- **Tools** the build installs only Rust through mise, since the lint tools run in Checks. `MISE_EXEC_AUTO_INSTALL=false` keeps `mise x` from installing the other 9 tools, which took 22 s.
- **Profile** the release profile takes `lto = "thin"` with the default codegen units, in place of fat LTO on one unit. Fat LTO ran on one core over all 267 crates on each build. The exe grew from 5.87 MB to 6.41 MB.
- **Timings** cold is the first run after the change, warm the next one with the cache filled. After #62 is warm with the fix of `mise x`. The 10x goal is out of reach on a fresh GitHub runner: setup, checkout, mise and the cache restore take 55 s before cargo starts.

| Step               | Before     | Cold       | Warm       | After #62  |
| ------------------ | ---------- | ---------- | ---------- | ---------- |
| mise setup         | 37 s       | 28 s       | 28 s       | 30 s       |
| Rust cache restore | none       | 5 s        | 13 s       | 11 s       |
| cargo build step   | 2 min 5 s  | 1 min 28 s | 50 s       | 39 s       |
| Build job          | 3 min 4 s  | 2 min 38 s | 1 min 51 s | 1 min 43 s |
| Whole run          | 3 min 36 s | 3 min 7 s  | 2 min 3 s  | 1 min 46 s |

## Update 2026-11-18: a push that changes no code cuts no release

- **Why** the push filter skips Markdown and `docs/` only. A push of another file outside the app still built and published a release, and the org moves each repo to the shared `affected` step of `workbench-soft/ci`.
- **Affected job** `release.yml` starts with an `affected` job on `ubuntu-latest`, which runs `workbench-soft/ci/actions/affected@main` with `since: release`. It compares the commit with the last `v*` tag. The build runs only on `run=true`, and a skipped build publishes nothing, since `release-gate.sh build` finds no build of the commit. A run by hand builds anyway.
- **One product** both crates ship in one exe, so the repo needs no `.github/affected.json`. Each file outside Markdown and `docs/` counts, and `Cargo.lock`, `mise.toml` and the workflow count as everything.
- **Node** the repo pins no Node, so the step needed workbench-soft/ci#37, which runs its script through `mise x node`.
- **Proof** `mise x -- node ci/scripts/affected.ts --since release` on `fae2173`, with `v2026.11.17.3` as the last tag:

| Base       | Commits after it                       | Result      |
| ---------- | -------------------------------------- | ----------- |
| `5e9d952`  | `fae2173`, `TODO.md` only              | `run=false` |
| `5e9d952^` | `5e9d952`, `scripts/smoke-windows.ps1` | `run=true`  |
