# TODO

## Code

- [ ] macOS has no stuck-fix timeout, so a failed `post_key` holds every key. No Mac here. [app-audits]
- [ ] Two pushes to `main` inside one build window take the same version, and the second publish fails at the tag push. The fix picks the version at publish, but the exe has it baked in. [app-audits]
- [ ] The release workflow keeps 3 releases, so one can vanish under an open Update dialog and the download 404s. A pipeline change. [app-audits]
- [ ] `per_page=100` on the shared releases repo stops updates past about 34 apps (55 of 100 slots used today). A `langflip-latest` release, as `reddit-desk-latest` does, changes the release format. [app-audits]
- [ ] No third-party licence notices ship beside the exe. It needs a tool such as cargo-about and a new release asset. [app-audits]
- [ ] `actions/checkout@v7` and `workbench-soft/ci/actions/setup@main` aren't pinned to a commit in the release job that reads `RELEASES_TOKEN`. The org setup action is shared, so pin it across all repos at once. [app-audits]
- [ ] The tray icon ships one 32 px bitmap, so Windows scales it at 125% (20 px) and 250% (40 px). A size per DPI needs a new icon per scale from `tray-icon`. [ux-audit]

## Other

- [ ] Install the latest checked Langflip main build on Windows: from the Langflip checkout run `mise run install` after updating to latest main; confirm the printed version and both autostart entries, then open a new ChatGPT conversation and type the first word in the wrong layout without waiting (denied) [settings-option-language-20261213]
- [ ] Verify the date-stamped Windows build with `mise run install` on latest main, including Cargo output, installed executable file version, and both autostart entries. [calendar-version]
