# Langflip

Langflip fixes a word typed in the wrong keyboard layout. Type `ghbd` with the English layout on, and it becomes «прив» as you type. The layout switches to Russian, and the rest of the word comes out right.

- **Languages** Russian (ЙЦУКЕН) and English (US QWERTY).
- **Words** any length. A word under 4 letters changes on Space, and only when the other layout gives a far more frequent word: `z` turns into «я», `пше` into `git`. Digits stay in the word, so `ьз3` turns into `mp3`.
- **Signs** `?`, `!`, `/`, `-` and the other signs end a word as Space does, and come out in the new layout: `rfr&` turns into «как?».
- **Systems** Windows 10 and later, macOS 13 and later.
- **Privacy** no typing log, and typed text stays on the PC. On Windows the one network call is the update check: GitHub sees the IP address and `Langflip/<version>`, about once a day. The current word lives in memory until the next one starts. The decision log in `%LOCALAPPDATA%\Langflip\langflip.log` holds key counts and app names, not letters.

## Screenshots

![ghbdtn rfr ltkf becomes привет как дела as you type](docs/screenshots/01-to-russian.png)
![The keys of hello world in the Russian layout become hello world](docs/screenshots/02-to-english.png)

`mise run demo` takes them again: it types into a demo window while Langflip runs, and takes the keyboard for about 5 seconds.

## Use it

- **Fix** happens while the word is typed, from the 4th letter, as soon as Langflip is sure. Otherwise on Space, Enter or Tab.
- **Undo** Pause on Windows, Ctrl+F12 on macOS. The word comes back as typed, even before Space. After Enter or Tab, Undo and Convert only switch the layout back and type nothing, so a chat doesn't send the word again. After the second Undo of the same word it becomes an exception and stays as typed from then on.
- **Backspace or Ctrl+Z** pressed right after a fix make the word an exception at once, also after a click in the same window. Cmd+Z on macOS.
- **Exceptions window** Exceptions, then Edit the lists in the tray menu opens two lists: words to leave as typed and words to always fix. A word per line. A pasted list adds many words at once, and deleted lines go from the list. On macOS the item opens the structured Settings page.
- **Convert by hand** Shift+Pause on Windows, Ctrl+Shift+F12 on macOS. A word of 1 or 2 keys converted this way gets fixed on Space from then on: `c` turns into «с».
- **A word on screen** letters typed onto it stay as typed.
- **Mac keyboards** the top row of a Mac keyboard runs the media keys by default, so F12 there takes fn as well: fn+Ctrl+F12.
- **First start** on Windows a dialog says Langflip is on, names the keys and shows where the icon sits.
- **Layout** the tray icon shows `EN` or `RU` in navy on a holo foil tile, and its tooltip names it.
- **Pause** click the tray icon to turn fixing off. The icon turns grey. Click again to turn it on.
- **Switch the layout** double-click the tray icon to swap Russian and English.
- **Tray menu** a right click opens it: fixing on and off, start at login, the list of exceptions, the menu language, Settings, quit. It follows the dark or light Windows theme, and speaks the system language until the Language submenu picks another: English, Russian, German, French, Spanish, Chinese, Japanese, Korean or Norwegian.
- **Autostart** the first start turns on start at login, with no question. On Windows a Task Scheduler task backs up the Run key. Uncheck Start at sign in in the tray menu to stop it.

The settings file is `%APPDATA%\Langflip\settings.toml` on Windows and `~/Library/Application Support/Langflip/settings.toml` on macOS. Its keys are in [docs/features.md](docs/features.md).

## Install it on Windows

Double-click `Langflip.cmd` in the repo folder. It builds Langflip, installs it and starts it.

- **Where** `%LOCALAPPDATA%\Programs\Langflip`, for the current user, with no admin rights.
- **Shortcuts** Langflip appears on the desktop and in the Start menu. A double click while Langflip runs opens Settings.
- **Remove it** Settings, Apps, Installed apps, Langflip, Uninstall. The settings file stays.
- **Needs** [mise](https://mise.jdx.dev) on `PATH`, then `mise install` once in the repo.

The release download is a bare `langflip.exe` with no installer yet. An installed Langflip updates itself from GitHub: a dialog offers each new release, with Update and Later.

## Run it from source

Install [mise](https://mise.jdx.dev), then:

```bash
mise install
mise x -- cargo run -p langflip
```

On macOS, allow Langflip (or the terminal running it) in System Settings, Privacy & Security, under Accessibility and Input Monitoring.

## Test it

| Command          | What it checks                                                                                                       |
| ---------------- | -------------------------------------------------------------------------------------------------------------------- |
| `mise run check` | format, strict types, clippy for Windows and macOS, unit and real settings-page tests                                |
| `mise run eval`  | false fixes and misses of the model on `model/testset.tsv`                                                           |
| `mise run smoke` | Windows only: runs Langflip and types into a test window. Close Punto Switcher first, and don't type for 10 seconds. |

`mise run e2e` builds the real settings server and checks edit, save, recovery,
invalid configuration and permission states in Chromium at desktop and narrow
widths in both themes. It uses disposable settings without keyboard hooks;
`mise run smoke` remains a separate native keyboard check.

## Build and release

```bash
# Windows
mise run build
# macOS (development)
mise x -- cargo build --release -p langflip
```

The binary lands in `target/release/`. `mise run install`, the same as a double click on `Langflip.cmd`, builds it and installs it on this PC in `%LOCALAPPDATA%\Programs\Langflip`, in place of the running copy. Windows builds stamp both Cargo packages with the Sydney date and sequence, then restore the checkout. Cargo encodes `2026.12.15.1` as `2026.1215.1`; the executable and installer show the full date. Local builds use sequence `0`; release builds use the release tag.

Each push to `main` that changes code makes a release. `.github/workflows/release.yml` builds `langflip.exe` on a GitHub Windows runner beside Checks. A failed Checks run cancels the build, and once Checks pass the release publishes `Langflip-<version>-windows-x64.exe` in the public [workbench-soft.github.io releases](https://github.com/workbench-soft/workbench-soft.github.io/releases), with a date version such as `v2026.10.30.1`. It needs the `RELEASES_TOKEN` secret. The exe is unsigned yet, and there is no macOS build.

## Rebuild the model

`mise run model` downloads the `wordfreq` word lists and writes `model/langflip.model` and `model/testset.tsv`. Run `mise run eval` after it.

## Docs

- [docs/features.md](docs/features.md) each feature and its limits.
- [docs/user-flows.md](docs/user-flows.md) the flows step by step.
- [docs/architecture.md](docs/architecture.md) modules, data and the path of a key press.
- [specs/layout-switcher.md](specs/layout-switcher.md) the plan and each change.

## License

The code is MIT. The model in `model/` comes from [wordfreq](https://github.com/rspeer/wordfreq) data and is under CC BY-SA 4.0, as that data is.

### Change settings and recover

Open **Settings** from the tray to change automatic correction, language, excluded
apps and the two word lists. Choose **Save changes** to apply the draft. A failed
save keeps the draft; a conflicting edit asks you to reload before saving again.
**Advanced: edit settings file** still opens the original TOML file.

A paused tray status opens the same page with a repair message. On macOS, use
**Open Accessibility** and **Open Input Monitoring**, enable Langflip in both
panels and choose **Check access again**. Langflip retries the keyboard connection
while it runs. If macOS still requires a restart, restart Langflip after granting
access. A malformed settings file stays intact until you repair it and reload.

### Preview Settings with a disposable file

Create `preview-settings.toml` in a temporary folder and put `enabled = false`
in it. Use this file for the preview so **Save changes** writes to the test
file. From the repository root, pass its path after `--`:

```sh
mise x -- cargo run -p langflip -- --settings-preview "path/to/preview-settings.toml"
```

Open the local URL printed in the terminal, then press Ctrl+C when you finish.
Preview mode runs without keyboard hooks or autostart changes.
