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

- [ ] On Windows, update Langflip to the latest published calendar version (accept its update prompt, or run `mise run install` from latest main); confirm the installed version and both autostart entries, then open a brand-new ChatGPT conversation and immediately type `ghbdtn`, expecting `привет`. Repeat in a new conversation with the Russian layout and type the keys for `address`, expecting `address`. If it still fails, attach the last 100 lines of `%LOCALAPPDATA%\\Langflip\\langflip.log`. [new-chat-first-word]
