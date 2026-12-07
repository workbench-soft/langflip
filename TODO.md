# TODO

## Code

- [ ] A rerun of Release after the tag push worked but `gh release create` failed sees the tag and publishes nothing. It happened live on 2026-12-07: run 47816181745 pushed `v2026.12.07.4`, then `gh release create` got HTTP 403. The fix belongs in the shared release template of `repo-ci`, so each app gets it. [app-audits]
- [ ] macOS has no stuck-fix timeout, so a failed `post_key` holds every key. No Mac here. [app-audits]
- [ ] Two pushes to `main` inside one build window take the same version, and the second publish fails at the tag push. The fix picks the version at publish, but the exe has it baked in. [app-audits]
- [ ] The release workflow keeps 3 releases, so one can vanish under an open Update dialog and the download 404s. A pipeline change. [app-audits]
- [ ] `per_page=100` on the shared releases repo stops updates past about 34 apps (55 of 100 slots used today). A `langflip-latest` release, as `reddit-desk-latest` does, changes the release format. [app-audits]
- [ ] No third-party licence notices ship beside the exe. It needs a tool such as cargo-about and a new release asset. [app-audits]
- [ ] `actions/checkout@v7` and `workbench-soft/ci/actions/setup@main` aren't pinned to a commit in the release job that reads `RELEASES_TOKEN`. The org setup action is shared, so pin it across all repos at once. [app-audits]
- [ ] The tray icon ships one 32 px bitmap, so Windows scales it at 125% (20 px) and 250% (40 px). A size per DPI needs a new icon per scale from `tray-icon`. [ux-audit]

## Setup

- [ ] After the accessibility PR passes and merges, run `mise run install` from the latest `main`, then verify the running process, Run key and Task Scheduler entry. Auto mode does not stop the current Langflip. [accessibility]
- [ ] Install langflip-v2026.12.07.5 with Undo after Enter, the hook watchdog and the restart note: accept the Update dialog, or run `mise run install` in the langflip checkout, since auto mode refuses to stop the running Langflip (denied) [layout-switcher]
- [ ] Auto mode: after this PR merges, fetch latest main, switch to it and run `mise run install`; then verify the printed version, running process, Run key and Task Scheduler entry. Run `mise run smoke` on the Windows desktop with other keyboard switchers closed. This session does not control that desktop. [ux-audit]
