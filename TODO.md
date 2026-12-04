# TODO

## Code

- [ ] A rerun of Release after the tag push worked but `gh release create` failed sees the tag and publishes nothing. A pipeline change only a live publish proves. [app-audits]
- [ ] macOS has no stuck-fix timeout, so a failed `post_key` holds every key. No Mac here. [app-audits]
- [ ] Undo before Space after a switch while typed does nothing. It needs a kept-word state in `Engine` and a save at word end. [app-audits]
- [ ] macOS doesn't retry the event tap after access is granted, so a restart is needed. No Mac here to test it. [app-audits]
- [ ] Windows drops a slow keyboard hook with no sign, and Langflip doesn't set it again. Needs a test on a device. [app-audits]
- [ ] The "update failed" dialog shows when the swap worked and only the restart failed. Changing it changes the message. [app-audits]
- [ ] Two pushes to `main` inside one build window take the same version, and the second publish fails at the tag push. The fix picks the version at publish, but the exe has it baked in. [app-audits]
- [ ] The release workflow keeps 3 releases, so one can vanish under an open Update dialog and the download 404s. A pipeline change. [app-audits]
- [ ] `per_page=100` on the shared releases repo stops updates past about 34 apps (55 of 100 slots used today). A `langflip-latest` release, as `reddit-desk-latest` does, changes the release format. [app-audits]
- [ ] No third-party licence notices ship beside the exe. It needs a tool such as cargo-about and a new release asset. [app-audits]
- [ ] `actions/checkout@v7` and `workbench-soft/ci/actions/setup@main` aren't pinned to a commit in the release job that reads `RELEASES_TOKEN`. The org setup action is shared, so pin it across all repos at once. [app-audits]
- [ ] macOS has no exceptions window: Edit the lists opens `settings.toml`. A window there needs AppKit code and a Mac to test it. [layout-switcher]
- [ ] The tray icon ships one 32 px bitmap, so Windows scales it at 125% (20 px) and 250% (40 px). A size per DPI needs a new icon per scale from `tray-icon`. [ux-audit]

## Setup

- [ ] After the accessibility PR passes and merges, run `mise run install` from the latest `main`, then verify the running process, Run key and Task Scheduler entry. Auto mode does not stop the current Langflip. [accessibility]

- [ ] Install the exceptions window build (c8d49b7), since auto mode refuses to stop the running Langflip: `mise run install` in `C:\WBS\langflip` (denied) [layout-switcher]

## Other

- [ ] Undo or Convert after Enter or Tab erases the word plus the end key, so in a chat Undo retypes and sends again. Limiting Undo to Space is a product call. [app-audits]
