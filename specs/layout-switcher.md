# Layout switcher

## One-pager

Only an explicit edit changes a word list. Undo and manual conversion affect the current text once.

## What it does for the person

Langflip fixes a word typed in the wrong keyboard layout. A person types `ghbdtn` with the English layout on, presses Space, and the word turns into «привет». Langflip then switches the layout to Russian for the next words.

- **Languages** Russian (ЙЦУКЕН) and English (US QWERTY).
- **Word length** words of any length. A word under 4 letters changes only at its end, and only when the other layout gives a far more frequent word: `z` turns into «я», `пше` into `git`. The person can add more short words to `fix_words`.
- **Systems** Windows 10 and later, macOS 13 and later.
- **Privacy** no remote services, telemetry or typing log. The Settings page stays on loopback. The current word sits in memory until the next word starts.

## User flows

1. **Auto fix** the person types a word in the wrong layout and presses Space, Enter or Tab. Langflip erases the word, types it in the right layout, switches the layout and types the key the person pressed.
2. **Undo** right after a fix the person presses Pause (Ctrl+F12 on macOS). Langflip puts the word back as typed, including before the word ends. The second Undo of the same complete word makes it an exception. After Enter or Tab, Undo only switches the layout back, since the message may be sent or the focus moved.
3. **Manual fix** the person presses Shift+Pause (Ctrl+Shift+F12 on macOS). Langflip converts the last word to the other layout, whatever the model says.
4. **Pause it** a left click on the tray icon turns fixing off and on, and the icon turns grey while off. The right click opens the menu: fixing on and off, start at login, Settings, quit.
5. **Autostart** the first start turns on start at login, with no question. The menu turns it off.
6. **First run on macOS** Langflip asks for Accessibility and Input Monitoring access and opens System Settings at that page.
7. **First run on Windows** a dialog says Langflip is on, names the Undo and Convert keys and shows where the tray icon sits.
8. **Shortcut while it runs** a double click on the desktop or Start menu shortcut opens Settings, since Langflip already runs in the tray.

## How it works: modules, files, data

The repo is a Cargo workspace.

- **`crates/langflip-core`** the platform-free part: key positions, the two layout tables, the word buffer, the model and the decision. Tests run on any OS.
- **`crates/langflip`** the app: the Windows layer (`src/windows`), the macOS layer (`src/macos`), the tray, the settings file.
- **`model/langflip.model`** the model file. `scripts/build_model.py` builds it from the `wordfreq` word lists. The app embeds it at build time.

### Keys, not letters

The platform layer turns each key event into a key position named after the US key (`KeyQ`, `Semicolon`) plus Shift. The core maps a position to a letter in each layout from static tables. `Semicolon` gives `;` in English and `ж` in Russian, so `hf,jnf` stays one word, «работа».

Space, Enter and Tab end a word. So do the sign keys, a sign in both layouts: `/`, `-`, `=`, `\` and a digit with Shift. A fix before a sign types the sign as the other layout gives it, so `ghbdtn&` turns into «привет?». Other keys (arrows, Esc, Delete) clear the word, and so do a mouse click, a shortcut with Ctrl, Alt or Win, and a switch to another window or field.

A focus change inside the same app clears the word too, since some apps send one per key. When the text before the caret still ends with that word, the word goes on as if no focus change came. A delayed Windows caret result is discarded when a word boundary, Backspace, manual fix or window change supersedes its request. A changed Windows focus notification whose event timestamp strictly precedes the first key of a fresh word keeps the tracked word and invalidates the old caret read. A protected field, an equal or later timestamp, and restored existing text still reset normally. Repeated focus resets can retain a longer candidate of at most 40 keys; only an exact word-boundary match from the current caret read restores it, including when the snapshot precedes some newly tracked keys. Ready replies are applied before the next word decision, without waiting for UI Automation. Key releases and modifier-only presses bypass the Windows engine borrow after replay handling. A busy state does not mark a key as missed when the caret-result notification or hook-health check cannot borrow it. The caret reply stays queued for the next key. A missed key or input-context change still takes the conservative reset path.

### Manual word lists

- [ ] **LF-MANUAL-01** WBS-79, 2026-12-28. At 22fc43d ordinary edits silently save unwanted exceptions. Remove learning from the shared engine on Windows and macOS. Backspace, Ctrl+Z, repeated Undo and manual conversion must preserve both lists. Keep the existing list editor and tray removal. Preserve existing settings on upgrade. Test repeated corrections, explicit entries and persistence with mise run check. Update the empty menu hint and guides. This supersedes earlier automatic learning rules.

### First-word parity on Windows

The first word in a new field follows the same layout rules as later words. Window and focus notifications can reach Langflip after the first key, particularly when a browser window is opening or switching.

- [x] **LF-FIRST-WORD-01** Associate each key with the live foreground window before tracking it. Late window notifications preserve the current word. Only focus events from the active window can update its context. A genuine window change discards the previous word, caret request and pending layout expectation. Windows regression cases compare the first two words in both layouts and verify state isolation on a window change.
- [x] **LF-FIRST-WORD-02** Read the caret promptly when a focus notification interrupts a tracked word in the same window. An early response from an element that still has focus can restore only an exact tracked candidate. The settled read handles ordinary continuation. Regression cases cover short first words before the settled read, a different field with existing text and a superseded response.
- [ ] **LF-FIRST-WORD-03** WBS-74, 2026-12-28. During LF-FIRST-WORD-VERIFY on Windows the 40-character read crossed the ChatGPT editor start. Limit both reads in caret/automation.rs to the focused document. At its start use no prefix. Inside it keep only the local word. The Windows caret tests passed. A live empty field returned 40 characters before clipping and 0 after. Repeat the installed checks below. Baseline ddebe98.
- [ ] **LF-FIRST-WORD-04** WBS-74, 2026-12-28. Follow up LF-FIRST-WORD-02 at 334b935. Focus interrupted a first key and the settled read returned no word. Retry an empty interrupted read up to 3 times at 40 ms intervals on the worker. Accept only a confirmed prefix for the same request. Windows tests passed for both layouts, including short words and superseded retries. Repeat the installed checks below.
- [ ] **LF-FIRST-WORD-VERIFY** On the published Windows build, type immediately in a new ChatGPT conversation, another text field in the same browser and a native editor after switching windows. Compare the first and next word in both layout directions. Confirm the installed version and both autostart entries.

### The decision

For each finished word the core builds 2 strings: as typed, and as the same keys give in the other layout. Each word of the model carries its Zipf frequency from `wordfreq`: 7 for «не», 3 for `git`, 0 for a word the lists lack.

1. The typed word is in the person's `keep_words`: keep it.
2. A word under 4 letters: fix it when the other string is at least 2 Zipf more frequent than the typed one. A word of 2 or 3 letters needs a Zipf of 3 or more, a word of 1 letter needs to be a real one letter word («я», «в», `a`, `i`). A word in `fix_words` gets fixed too.
3. A longer word in the dictionary of its layout: keep it, unless the other string is a dictionary word at least 3 Zipf more frequent.
4. Score both strings: the mean log probability per letter from the letter-triple table of each language, with start and end marks.
5. Fix it when the other string is in its dictionary and scores higher, or when it scores higher by the threshold.

A trailing key that is punctuation in one layout and a letter in the other (`hello,`, `руддщю`) is scored both as part of the word and apart from it. A comma after an English word typed right stays a comma. A «ю» after an English word typed in Russian turns into a full stop.

### Fixing

1. The key hook decides inside the callback. The model answers in microseconds.
2. A word to fix: the hook swallows the end key and posts the fix to the main thread.
3. The main thread sends Backspaces, the new word as Unicode text, the end key, and a closing marker key. Each injected event carries the Langflip tag, and the hook passes tagged events through.
4. Keys the person presses before the closing marker arrives are held by the hook and replayed after it with a marker of their own, so fast typing keeps its order on a busy PC too.
5. The main thread asks the window in focus to switch the layout.

### Windows

- **Hooks** `WH_KEYBOARD_LL` and `WH_MOUSE_LL` in the Langflip process, no DLL in other processes.
- **Input** `SendInput` with `KEYEVENTF_UNICODE`. The tag sits in `dwExtraInfo`.
- **Layout** `GetKeyboardLayout` of the focus window's thread reads it. `WM_INPUTLANGCHANGEREQUEST` to the focus window switches it.
- **Skipped windows** password fields (`STATE_SYSTEM_PROTECTED` of the focused object), elevated windows when Langflip runs without admin rights, and apps in the exclusion list.
- **MSAA ownership** each child and state VARIANT is cleared by its owner on every return path. The Windows 101 bindings do not release them on drop; use the native integer conversion and keep the same protected-state mask.
- **Windows 101 compatibility** caret text uses the length-prefixed UTF-16 BSTR directly (including non-BMP characters), with replacement for malformed sequences. The task dialog callback accepts the native unsigned notification and retains the created-event-only behavior.
- **Idle** the tray icon reads the layout every 250 ms for 2 s after a key, a click or a window change, then stops. A fix on its way keeps the reads going until it ends, and so does an admin window in front, whose keys the hooks don’t see.
- **Start with Windows** the first start writes a value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, and the tray toggles it.

### macOS

- **Hook** a `CGEventTap` on the session. The tap comes back on after `kCGEventTapDisabledByTimeout`.
- **Input** `CGEventKeyboardSetUnicodeString`. The tag sits in `kCGEventSourceUserData`.
- **Layout** Text Input Sources (`TISCopyCurrentKeyboardInputSource`, `TISSelectInputSource`).
- **Skipped** secure input (`IsSecureEventInputEnabled`) and apps in the exclusion list.
- **App changes** the frontmost app's process id changes, and the word clears.
- **Start at login** a LaunchAgent plist with `RunAtLoad`, written on the first start. macOS shows its own "Background item added" notice, with no question.

### Settings

`%APPDATA%\Langflip\settings.toml` on Windows, `~/Library/Application Support/Langflip/settings.toml` on macOS.

- **`enabled`** fixing on or off.
- **`excluded_apps`** apps Langflip leaves alone: the executable name on Windows (`wow.exe`), the app name on macOS (`Terminal`).
- **`keep_words`** words to leave as typed. The second Undo adds to it, and so do Backspace and Ctrl+Z right after a fix.
- **`fix_words`** words of 1 or 2 letters to fix. Shift+Pause on such a word adds to it.

## Limits

- **Layouts** only US QWERTY and Russian ЙЦУКЕН. On the macOS `Russian` layout (not `Russian - PC`) the `ё` key sits elsewhere, so `ё` words may miss.
- **Replayed keys** keys typed during a fix replay before the layout switch lands, so they keep the old layout.
- **Admin windows** Langflip skips them unless it runs as admin.
- **macOS testing** the macOS layer compiles on CI. It has had no run on a Mac yet.

## Launch

- **Distribution** GitHub Releases, then `winget` and a Homebrew cask.
- **Signing** a Windows code signing certificate against SmartScreen and antivirus flags. Apple Developer ID and notarization for macOS. Outside the App Store: its sandbox blocks input to other apps.
- **Updates** a check of GitHub Releases, through the `app-update` skill.
- **Site** a Langflip page on `workbench-soft.github.io` with the downloads. The `seo-setup` skill sets up search.
- **Ads** AdSense on the site only. The app sees each key press, and ads in it would cost trust.
- **Marketing** people who type in Russian and English daily: developers, translators, students. First channels: Habr, Telegram channels about Windows and Mac tools, the `marketing` skill.

## Changes

### 2026-10-30 First version

- **Why** the person wants a Punto Switcher of their own: Russian and English only, words of 4 letters or more, Windows and macOS. The plan came from a reverse engineering pass over Punto Switcher 4.5.0.583.
- **Changes**
  - `crates/langflip-core`: key positions, layout tables, buffer, model loader, decision, tests.
  - `scripts/build_model.py` and `model/langflip.model`: the model from `wordfreq`.
  - `crates/langflip`: Windows hooks, input, tray, settings, autostart. macOS event tap, input, tray.
  - CI: format, lint, tests and a macOS compile check on the self-hosted runner.
- **Steps** spec, workspace and core, model, Windows layer, macOS layer, docs and CI.
- **Docs** README, `docs/architecture.md`, `docs/user-flows.md`, `docs/features.md`, `CHANGELOG.md`.
- **Course changes from the first plan**
  - Static layout tables replace `ToUnicodeEx` and `UCKeyTranslate`. Langflip supports 2 fixed layouts, and the tables give the same letters on both systems.
  - A `tray-icon` menu and a settings file replace a Tauri settings window for the first version.
  - Only Space, Enter and Tab end a word. Retyping a digit or `/` after the layout switch could land in the old layout, so those keys clear the word.
  - The threshold is 1.0. `mise run eval` measured at most 0.08% false fixes and 1.6% (English) to 3.8% (Russian) misses on words outside the dictionary.
  - `mise run smoke` types into a test window on Windows. It needs Punto Switcher closed and nobody typing for 10 seconds.

### 2026-10-30 Click to pause, autostart from the first start

- **Why** the person wants a quick way to turn Langflip off for a while, and Langflip starting with the system right after install, with no question.
- **Changes**
  - `tray.rs`: a left click on the icon turns fixing off and on. The right click opens the menu. The tooltip says whether fixing is on.
  - `settings.rs`: `load` tells the caller when the settings file did not exist yet, which marks the first start.
  - `windows.rs`: the first start writes the Run key. Each later start with autostart on rewrites the path, so a moved `langflip.exe` still starts.
  - `macos.rs`: autostart through a LaunchAgent, `~/Library/LaunchAgents/com.workbenchsoft.langflip.plist` with `RunAtLoad`, written on the first start. The tray menu gets the «Запускать при входе» toggle on macOS too.
- **Steps** spec, tray click, autostart on both systems, docs.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-10-30 Windows releases

- **Why** the person wants a `langflip.exe` to download, without building it from source.
- **Changes**
  - `.github/workflows/release.yml`: after Checks pass on a push to `main`, the self-hosted runner builds the release `langflip.exe`, tags the commit with a date version (`v2026.10.30.1`) and publishes `Langflip-<version>-windows-x64.exe` as release `langflip-v<version>` in the public `workbench-soft/workbench-soft.github.io` repo. The last 3 releases stay.
  - `.github/scripts/next-version.sh` and `release-notes.sh`: the date version and the notes from `feat`, `fix` and `perf` commits, the same scripts as Tickalot.
- **Limits** the exe is unsigned, so SmartScreen warns on the first run. No macOS build: it needs a Mac runner. The `RELEASES_TOKEN` secret has to be set first, and the run stops before tagging without it.
- **Docs** README, `CHANGELOG.md`.

### 2026-10-30 The current layout on the tray icon

- **Why** the person wants to see the current layout on the tray icon, the way the Windows language bar shows it.
- **Changes**
  - `tray.rs`: the icon shows `EN` on blue or `RU` on red in white letters, drawn from a 5 by 7 pixel font. Off turns the background grey and keeps the letters. A layout other than Russian or English shows the old split square. The icon redraws only when the layout or the on state changes.
  - `windows.rs`: a thread timer every 250 ms reads the layout of the window in front and passes it to the tray.
  - `macos.rs`: the 0.2 s tray timer reads the current input source and passes it to the tray.
- **Limits** a switch shows up within 250 ms, since Windows sends no event to another process when the layout of a window changes.
- **Steps** spec, tray icon, timers on both systems, docs.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-10-30 Switch the layout with a double click on the tray icon

- **Why** the person wants to switch the layout from the tray icon with a double click.
- **Changes**
  - `tray.rs`: 2 left clicks within 0.5 s give `Action::SwitchLayout`. A single click waits those 0.5 s before it pauses fixing, so a double click leaves fixing as it was. Both systems report each click, so one rule covers them.
  - `windows.rs`: a click on the tray puts the taskbar in front. Langflip keeps the last window in front other than the taskbar, the tray overflow included. The double click brings it back and posts `WM_INPUTLANGCHANGEREQUEST` to it. The icon timer reads that window's layout.
  - `macos.rs`: the double click selects the input source of the other language.
- **Limits** Russian turns English and English turns Russian. Any other layout turns English. The pause comes 0.5 s after the click.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-10-30 Switch the layout while the word is typed

- **Why** the person wants Langflip to act like Punto Switcher: fix the word while it is typed, once it has 4 letters or more, and leave Space to the person.
- **Changes**
  - `decide.rs`: `decide_prefix` judges an unfinished word. It keeps the word while the typed letters start a word in the dictionary of their layout or a word in `keep_words`. It switches when the same keys in the other layout start a dictionary word there and score higher. A key that is punctuation in the current layout, `hello,`, waits for the next key.
  - `model.rs`: each language keeps the set of dictionary word starts, and scores a word start without the end mark.
  - `lib.rs`: `Engine::key` takes the current layout and returns a fix. The fix erases the typed letters, types them and the new key in the other layout, and switches the layout. One switch per word. Space then ends the word with no second decision, and Undo puts the whole word back.
  - `windows.rs`, `macos.rs`: a letter key can carry a fix, with no end key to retype. On Windows the held keys wait up to 100 ms for the layout switch to land before they replay.
  - `examples/evaluate.rs`: scores the whole path, typing each test word key by key.
- **Limits** a rare word whose first letters start a word of the other language can switch early. Undo puts it back and keeps it from then on.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-10-30 The tray switch keeps the layout in other windows

- **Why** after a double click on the tray icon, going to another window could bring the old layout back, and the icon with it. The person wants the layout they picked to stay.
- **Cause** Windows keeps one layout for all windows. A window that gets the switch request before it is back in front switches alone, and at the next focus change Windows puts the shared layout back. Right after `SetForegroundWindow` the front window is still empty for a moment, so the request lost that race at times.
- **Changes**
  - `windows.rs`: the double click brings the window back, then a 20 ms timer waits until that window is in front and only then posts `WM_INPUTLANGCHANGEREQUEST`. It gives up waiting after 0.5 s and posts anyway. The icon timer skips its reading while the switch waits, so the icon doesn't flicker back.
- **Tried** `ITfInputProcessorProfileMgr::ActivateProfile` with `TF_IPPMF_FORSESSION` from Langflip's own thread. It returned OK and changed no window.
- **Docs** `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-10-30 Short words and words with digits

- **Why** the person wants short words fixed too, down to one letter: `z` should turn into «я», `yt` into «не». Words with digits such as `mp3` should come out right as well.
- **Rule for words under 4 letters** Langflip waits for Space, Enter or Tab. It fixes the word only when the typed letters are no word of their layout and the same keys in the other layout give a word from its dictionary. No score fallback: a short string scores too noisily.
- **Changes**
  - `scripts/build_model.py`: the dictionary gains short words of 2 and 3 letters with a Zipf frequency of 4.5 or more, the one letter words (`a`, `i`; «а», «в», «и», «к», «о», «с», «у», «я»), and tokens with digits such as `mp3`, `ps4`, `3d`. The test set gains the short words, to measure misses and false fixes.
  - `layout.rs`: the digit keys 1 to 9 and 0 join the word. They type the same digit in both layouts. A digit with Shift still clears the word, since Shift gives other signs in each layout.
  - `decide.rs`: the 4 letter minimum counts letters, not digits. Shorter words go by the dictionary only.
  - `windows.rs`, `macos.rs`: map the digit keys.
- **Limits** a rare Russian word such as «ем» can turn English when its keys give a frequent English word (`tv`). Undo puts it back and keeps it. One letter words such as `c`, `d`, `j` typed alone in English turn Russian.
- **Docs** README, `docs/features.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-10-31 Install from the repo with a double click

- **Why** the person wants to start Langflip from the repo with one double click. Once installed, Langflip should sit on the desktop, in the Start menu and in the list of installed apps, as other programs do.
- **Choice** the double click installs and starts the build, rather than running it from `target`. A copy run from `target` would move the autostart path into the repo.
- **Changes**
  - `Langflip.cmd` at the repo root: runs `mise run install` and keeps the window open only on an error.
  - `scripts/install-windows.ps1`: adds a desktop and a Start menu shortcut, copies the uninstaller and writes the entry in Settings, Apps under `HKCU\...\Uninstall\Langflip`.
  - `scripts/uninstall-windows.ps1`: stops Langflip, removes the autostart, the shortcuts, the entry and the program folder. The settings file stays.
- **Limits** the release download is still a bare exe with no installer. The double click needs mise on `PATH`.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-10-31 An exception after 2 undos, and the list in the tray menu

- **Why** a single Undo kept the word forever, so one slip of the Pause key made a lasting exception. The person wants a word kept only after they undo its fix twice, and wants to see the exceptions in the tray menu.
- **Rule** the first Undo of a word puts it back once, and the next time Langflip fixes it again. The second Undo of the same word adds it to `keep_words`, and Langflip leaves it as typed from then on. The count lives in memory only, so a restart sets it back to 0.
- **Changes**
  - `lib.rs`: `Engine` counts undos per word and adds the word to `keep_words` on the second one.
  - `tray.rs`: the right click menu gets the «Исключения» submenu with each word of `keep_words`. A click on a word removes it from the list. An empty list shows «Пока нет», greyed out.
  - `windows.rs`, `macos.rs`: refresh the submenu after an Undo and after the settings file changes, and save the file when a word is removed.
- **Privacy** the count of a word undone once stays in memory, never on disk. `settings.toml` holds only the words that became exceptions, as before.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-10-31 An app icon in the art deco style

- **Why** the person wants a striking icon for Langflip. They picked icon 08 of the 2nd round of drafts: a gold А and Я under a sunburst, in a double gold frame on black.
- **Choice** the icon goes on the exe, so the desktop and Start menu shortcuts and Settings, Apps show it. The tray keeps its live `EN` or `RU` icon, since it shows the layout.
- **Changes**
  - `crates/langflip/assets/icon.svg` and `icon.ico`: the source and a `.ico` with 16 to 256 px inside, made by the `icon-styles` export script.
  - `build.rs`: `winresource` puts `icon.ico` into `langflip.exe`.
  - `design/icons/2026-10-31` and `design/icons/2026-10-31-2`: both rounds of 10 drafts, kept for later, with the pick in `picked.txt`.
- **Docs** `docs/features.md`, `CHANGELOG.md`.

### 2026-10-31 The tray icon matches the app icon

- **Why** the person wants the tray icon to look like the new art deco app icon, and still show the layout in small letters with a stroke.
- **Look** the app icon with `EN` in light blue or `RU` in coral in the bottom right corner, on a dark stroke. Another layout shows the app icon alone. Off turns the whole icon grey.
- **Changes**
  - `crates/langflip/assets/tray/en.svg`, `ru.svg`, `other.svg`: the sources. `mise run tray-icons` renders each to a 32 px PNG next to it through `resvg`.
  - `tray.rs`: decodes the built in PNG for the layout with the `png` crate, and greys it when fixing is off. The 5 by 7 pixel font goes.
- **Docs** `docs/features.md`, `CHANGELOG.md`.

### 2026-10-31 A marker icon with Z and Я

- **Why** the person found the art deco icon and its tray overlay ugly. In 2 more rounds they picked a hand drawn marker style with one Latin and one Cyrillic letter: Z and Я, which share a key.
- **Look** the app icon has a black Z and Я in marker over a yellow highlighter stripe on cream. The tray shows a black `EN` or `RU` drawn big on a yellow tile, and the app icon for another layout. Off turns it grey, as before.
- **Changes**
  - `crates/langflip/assets/icon.svg` and `icon.ico`: the new app icon.
  - `crates/langflip/assets/tray/*.svg` and `*.png`: the new tray icons. `tray.rs` stays as it is.
  - `design/icons/2026-10-31-3` and `2026-10-31-4`: rounds 3 and 4 of the drafts, with the pick in `picked.txt`.
- **Docs** README, `docs/features.md`, `CHANGELOG.md`.

### 2026-10-31 A holo foil icon

- **Why** the person wants a neon icon. From the 5th round of drafts they picked icon 10: a navy А and Я on an iridescent foil card with a diagonal shine.
- **Look** the app icon is the foil card with А and Я. The tray shows a navy `EN` or `RU` drawn big on the same foil tile, and the app icon for another layout. Off turns it grey, as before.
- **Changes**
  - `crates/langflip/assets/icon.svg` and `icon.ico`: the new app icon.
  - `crates/langflip/assets/tray/*.svg` and `*.png`: the new tray icons. `tray.rs` stays as it is.
  - `design/icons/2026-10-31-5`: round 5 of the drafts, with the pick in `picked.txt`.
- **Docs** README, `docs/features.md`, `CHANGELOG.md`.

### 2026-10-31 Autostart through the Task Scheduler too

- **Why** after a reboot on 2026-10-31 Explorer ran OneDrive and LM Studio from the Run key and skipped Langflip. The Shell-Core log gives no reason. The person wants Langflip to start at each sign in without fail.
- **Choice** a second path next to the Run key: a `Langflip` task in the Task Scheduler. It starts `langflip.exe` at sign in, then every minute for 15 minutes. A copy already running exits at once on the mutex, so extra starts cost nothing.
- **15 minutes** a later Quit from the tray stays a quit until the next sign in.
- **Each path restores the other** a start with either the Run value or the task in place counts autostart as on and writes both again.
- **Changes**
  - `autostart.rs`: the Run key code moves out of `windows.rs`, and `schtasks.exe` creates and deletes the task, with no console window.
  - `scripts/uninstall-windows.ps1` deletes the task. `scripts/install-windows.ps1` prints whether the task is there.
- **Docs** README, `docs/features.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-11-01 Go on with a word already on screen

- **Why** the person comes back to a word and types more letters onto it. Langflip judged those letters as a new word and could switch them to the wrong layout. The person wants them judged as the rest of that word, in its language.
- **Rule** the word before the caret sets the language.
  - Letters typed in the layout of that word stay as typed.
  - Letters typed in the other layout turn into the word's layout once the whole word starts a dictionary word of it while typed, or is one at Space. `привет` with `cndbt` typed in English gives «приветствие».
  - Otherwise the letters stay as typed, so `Windows` with «ом» stays «Windowsом».
- **How Langflip learns the word**
  - **Backspace after Space** the person erases the Space after a word: Langflip takes the word back from memory. Only after Space, since Enter in a chat sends the message.
  - **Windows** after a click, an arrow key, a sign, a shortcut or a focus change, a separate thread reads up to 40 characters before the caret through UI Automation, 40 ms later. The text stays in memory and goes when the next word starts.
- **Changes**
  - `layout.rs`: `word_before` finds the word a text ends with, its layout and its keys.
  - `decide.rs`: `decide_continued` judges the letters added to such a word.
  - `lib.rs`: `Engine` keeps the keys of the word already on screen apart from the keys typed now, and a fix erases and types only the new ones. `continue_word` takes the text before the caret. `backspace` takes the last word back after Space.
  - `caret.rs`: the UI Automation thread on Windows.
  - `windows.rs`, `macos.rs`: pass Backspace with the end key. Windows asks for the text before the caret where the word got lost.
- **Limits**
  - macOS takes a word back only through Backspace after Space. A click or an arrow there still starts a new word.
  - An app without the UI Automation text pattern gives no text, and Langflip starts a new word as before.
  - Chromium and Electron apps turn on their accessibility tree for the first UI Automation call, which costs them some memory.
- **Docs** `docs/features.md`, `docs/architecture.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-11-01 A decision log in every build, and no fix after a missed key

- **Why** the person still sees English letters left in front of a fixed word, such as `ghbdпривет`. The installed build writes no log, so nobody can tell which app and which step lost the keys.
- **Log** each build appends to `%LOCALAPPDATA%\Langflip\langflip.log`, local time first. At 1 MB it moves to `langflip.old.log`, so the two files stay under 2 MB.
- **What it holds** decisions only: key counts, the layout, the app name in front, focus changes, a word dropped and why, keys the hook missed, a `SendInput` that typed less than asked. The keys of a word stay out, as AGENTS.md requires.
- **Missed key** while a tray call waits on Explorer, Windows runs the keyboard hook inside it and the hook finds the state in use. That key goes to the app unseen. Before, the rest of the word could still get a fix, which erased only the keys seen and left the earlier ones. Now the word waits for its end key with no fix.
- **Missed key during a fix** the hook held keys only through the state. A key missed while a fix was on its way reached the app before the fix's Backspaces, which then erased it in place of a typed letter. The pending flag and the held keys move out of the state, so the hook always holds them.
- **Changes** `log.rs` new, `windows.rs`, `main.rs`, `Cargo.toml`.
- **Docs** README, `docs/features.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-11-01 Letters keep their order on a busy PC

- **Why** the person sees mixed up letters when the PC is slow.
- **Gap after the marker** the fix's marker cleared the pending flag before the held keys replayed. Keys pressed in that gap reached the app ahead of the held ones. The main thread also slept up to 100 ms there, which widened the gap. Now the held keys replay with a marker of their own, and keys wait until the last marker arrives. A count of markers on their way, a queued fix included, decides when.
- **Layout wait** held keys wait up to 500 ms for the window to take the layout of the fix, on a 10 ms timer in place of a sleep, so the hook keeps holding keys.
- **Stale layout** a busy window reports the old layout for a while after the fix, though the keys typed in it already land in the new one. The engine read the next word in the old layout and could fix it back. For 500 ms after a fix, or until the window reports it, the engine takes the layout of the fix.
- **Changes** `windows.rs`.
- **Docs** `docs/architecture.md`, `CHANGELOG.md`.

### 2026-11-16 A welcome on the first start, a tray menu that fits the theme, the layout in the tooltip

- **Why** a UX audit of the tray app. After install nothing shows but a tray icon, which Windows 11 hides under the ^ arrow, so the person can't tell Langflip runs or learn its keys. The tray menu stays light on a dark Windows. Menus and dialogs blur on a screen scaled past 100%. A screen reader hears the tooltip, which names no layout.
- **Welcome** the first start on Windows shows a dialog: Langflip is on, Pause undoes a fix, Shift+Pause converts by hand, where the icon sits and what its clicks do. It runs on a thread of its own, as the update dialog does, so the hooks keep working. A dev build skips it, so `mise run smoke` sees no dialog.
- **Theme** at start Langflip asks uxtheme to let its menus follow the system theme (`SetPreferredAppMode(AllowDark)`, ordinal 135, Windows 10 1809 and later). An older build skips the call.
- **High DPI** the exe manifest declares Per Monitor V2 DPI awareness, so the tray menu and the dialogs draw at the screen's scale.
- **Tooltip** a second line names the layout, `Layout: RU`. A third layout shows no line.
- **Changes** `welcome.rs` new, `theme.rs` new, `windows.rs`, `main.rs`, `tray.rs`, `update.rs`, `language.rs` tests, `locales/app.yml`, `build.rs`.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `CHANGELOG.md`.

### 2026-11-16 Langflip sleeps while the PC is idle, and starts fixing sooner

- **Why** a performance pass over the apps. Langflip runs all day, so its idle cost and its start at sign in count most. Measured on this PC, an idle Langflip woke about 900 times a minute: the 250 ms layout timer for the tray icon, at about 4 thread wakeups per tick. Each start also waited on `schtasks.exe` before it set the keyboard hook, 66 to 150 ms in which typed words got no fix.
- **Idle** the layout timer runs only for 2 s after a key, a click or a focus or window change, the events that can switch a layout, and stops after that. A fix still waiting for its end marker keeps the timer, since the timer lets its held keys go after 1 s. The tray double click still works: the click wakes the timer for longer than its 500 ms wait. An admin window in front keeps the timer, since Alt+Shift there passes the hooks unseen.
- **Start** the Run value and the sign in task get rewritten on a thread of their own, so the hooks no longer wait for `schtasks.exe`. Both autostart paths stay as they are. A tray toggle of autostart waits for that thread, so the two schtasks.exe calls can’t cross.
- **Kept out** `SendInput` on a thread apart from the hook: 30% shorter fixes in a test program, but the change reorders the fix and the layout switch, and only `mise run smoke` proves it.
- **Changes** `windows.rs`.
- **Docs** `docs/architecture.md`, `docs/features.md`, `CHANGELOG.md`.

### 2026-11-17 The shortcuts open the settings while Langflip runs, and access keys in the tray menu

- **Why** the UX audit found that a double click on the desktop or Start menu shortcut does nothing while Langflip runs, so the person can't tell whether it started. A dialog at each second start would show at each sign in, since the Run key and the sign in task both start Langflip. The owner approved a `--show` argument on the shortcuts only.
- **Show** the shortcuts start `langflip.exe --show`. A start with `--show` while Langflip runs signals the named event `Local\LangflipShow` and quits. The running copy waits on that event on a thread of its own, posts `WM_APP_SHOW` to its main thread and opens the settings file, as the tray item does. The second copy calls `AllowSetForegroundWindow` first, so the editor comes to the front. A start with `--show` while Langflip doesn't run starts it as usual.
- **Autostart** the Run value and the sign in task keep their command line with no `--show`, so a sign in still opens no window.
- **Access keys** the tray menu items get an `&` access key in each of the 9 catalogs, so a key press picks an item once the menu is open. Chinese, Japanese and Korean put the Latin letter in brackets after the text, as Windows does. macOS strips the `&`.
- **Changes** `show.rs` new, `windows.rs`, `main.rs`, `locales/app.yml`, `scripts/install-windows.ps1`, `language.rs` tests.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-11-24 Words under 3 letters stay, Backspace and Ctrl+Z make an exception, a word on screen stays as typed

- **Why** Langflip changes tiny words the person wants left alone. The person wants words under 3 letters left as typed, apart from the ones they add. A fix the person erases with Backspace or takes back with Ctrl+Z should become an exception at once. Letters typed onto a word already on screen should stay as typed.
- **Words under 3 letters** a word of 1 or 2 letters (digits don't count) changes only when the person added it to `fix_words` in `settings.toml`. Shift+Pause (Ctrl+Shift+F12 on macOS) on such a word converts it and adds it to `fix_words`, so the next time Langflip fixes it on Space. Words of 3 letters keep the dictionary rule.
- **Backspace or Ctrl+Z after a fix** when the first key after a fix is Backspace, or Ctrl+Z (Cmd+Z on macOS), the word as typed goes to `keep_words` at once and leaves `fix_words`. The key itself goes through to the app as usual. A switch while typed counts too: the whole word, read in the layout it was typed in, goes to `keep_words` once it ends.
- **Pause** Undo keeps its rule: the second Undo of a word makes it an exception.
- **A word on screen** letters typed onto a word already on screen, after a click, an arrow or Backspace after Space, stay as typed in each layout. `decide_continued` goes. Langflip still reads that word, so the new letters don't get judged as a word of their own.
- **Changes**
  - `decide.rs`: `SHORT_LETTERS = 3`. A word under it changes only through `fix_words`. `decide_continued` goes.
  - `lib.rs`: `Engine` holds `fix_words`, marks the first key after a fix, and `reject` moves the word into `keep_words`. `convert` of a short word adds it to `fix_words`. `lists_changed` tells the platform layer to save.
  - `settings.rs`: `fix_words` in `settings.toml`.
  - `windows.rs`, `macos.rs`: Backspace and Ctrl+Z (Cmd+Z) right after a fix call `reject`, and the lists get saved after a change.
- **Privacy** `settings.toml` holds only the words that became exceptions or that the person converted by hand, as before.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-12-04 Word frequency decides, short words change at Space, signs end a word

- **Why** the person sees long words left as typed and wrong words caught. They want `git` typed as `пше` and `z` typed for «я» to change once the word ends. They want popular words to win over rare ones.
- **Audit** `mise run eval` scores single words well: 0.08% to 0.35% misses on dictionary words. The misses come from the way words reach the decision. The decision log of 2026-11-30 to 2026-12-04 gives the counts.
  - **Focus inside an app** 209 words lost a key to a focus event in the middle, 8% of 2502 finished words. Chromium and Electron apps such as ChatGPT send one with a new child id while the person types. The caret read then found the word on screen, so Langflip kept it as typed.
  - **Signs** 211 words ended in a key such as `?`, `!` or `/`. Those keys cleared the word with no decision, so `ltkf?` stayed.
  - **Full stop after English** `hello.` typed in Russian gives `руддщю`. The «ю» is a letter in Russian and a full stop in English, so neither reading passed and the word stayed.
  - **Short words** words under 4 letters changed only through the dictionary, and words under 3 only through `fix_words`. `git` sits at Zipf 3.4, under the 4.5 the dictionary needs.
- **Rule** see "The decision". Frequency replaces the dictionary test for words under 4 letters, and lets a very common word beat a rare dictionary word for longer ones. Words under 4 letters still wait for Space.
- **Changes**
  - `scripts/build_model.py`: the model file `LFM2` keeps a Zipf byte per dictionary word, and a list of short words with their Zipf. The test set gains the one letter words.
  - `model.rs`: reads `LFM2`, `zipf` returns a word's frequency.
  - `decide.rs`: the frequency rules. A trailing «ю», «б» or «ж» after an English word turns into its sign.
  - `layout.rs`: sign keys with the sign each layout types, Shift included.
  - `lib.rs`: `Engine::sign` ends a word on a sign key. `reset` keeps the lost word, and `continue_word` brings it back when the screen still ends with it.
  - `windows.rs`, `macos.rs`: map the sign keys and send them to `Engine::sign`.
- **Limits** a one letter English word such as `d` turns into «в» at Space. Backspace or Ctrl+Z right after the fix keeps it from then on.
- **Docs** README, `docs/features.md`, `docs/architecture.md`, `CHANGELOG.md`.

### 2026-12-04 Ctrl+Z after a fix keeps working past a focus change, and a window to edit the exceptions

- **Why** the person wants Ctrl+Z after a fix to make an exception each time. They also want a window where they add and remove exceptions with ease, many at once.
- **Ctrl+Z** the decision log of 2026-12-03 shows Ctrl+Z right after a fix makes an exception. A focus change or a click between the fix and Ctrl+Z cleared the mark of the fix, so Ctrl+Z then made none. Chromium apps send such focus events on their own. The mark now stays until the person types a key, ends a word or goes to another window.
- **Window** the «Исключения» submenu of the tray gets «Изменить список…» at its top. It opens a window with 2 lists, a word per line:
  - **Не исправлять** `keep_words`, the words Langflip leaves as typed.
  - **Всегда исправлять** `fix_words`, the words Langflip fixes at their end, of any length now.
  - **Bulk** the person pastes or deletes many lines at once. Spaces and tabs split words too. Save stores both lists in `settings.toml`, lowercase, with no repeats. Cancel or Esc closes the window with no change.
  - **No fixes inside** Langflip leaves keys typed into its own windows as typed, so `ghbdtn` goes into the list as typed.
- **macOS** the item opens `settings.toml`, where both lists sit. No Mac here to build a window on.
- **Changes**
  - `lib.rs`: `reset` keeps the mark of the last fix and the word it would keep. `forget_fix` clears it when the window changes.
  - `exceptions.rs` new: the Windows window, on a thread of its own, as the dialogs run.
  - `tray.rs`: the menu item and `Action::EditExceptions`.
  - `windows.rs`: opens the window, takes the saved lists into the engine, and skips its own windows.
  - `macos.rs`: the item opens the settings file.
  - `locales/app.yml`: the menu item and the window text in the 9 languages.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, `docs/architecture.md`, `CHANGELOG.md`.

## 2026-12-05 — Settings and recovery

- **Ready means active** the macOS tray stays paused until Accessibility, Input
  Monitoring and an enabled keyboard event tap are all available. The existing
  tray timer retries access at most once every two seconds without repeating
  system permission prompts. A paused status opens the repair page.
- **Invalid configuration** malformed or unreadable settings pause correction.
  Reload keeps the previous known word lists and app exclusions until a valid
  replacement is read. Saving never replaces a malformed original with defaults.
- **Structured settings** Settings opens a local page with named controls for
  automatic correction, language, excluded apps and both word lists. Changes
  apply on Save. Advanced opens the original TOML file for manual editing.
- **Explicit outcomes** Save confirms only after the atomic file replacement.
  Failure and unknown results keep the draft. External edits cause a conflict;
  Reload asks before discarding unsaved changes. Request timeouts are bounded.
- **Keyboard and display** all controls use native labels, focus indicators and
  44-pixel buttons. Save restores the initiating control's focus. Errors remain
  visible and receive focus. The page supports light/dark and narrow viewports,
  reduced motion and all nine existing menu languages.
- **Local scope** the page binds only to loopback with a random per-process path.
  Host and mutating Origin checks, bounded requests and a same-origin content
  policy keep settings off other sites. No word lists enter logs or remote calls.
- **Idle cost** the page has no background polling. The server blocks on incoming
  requests; the native tray avoids repeated icon/status writes when unchanged.

### Verification

Rust tests cover invalid startup, repair without losing lists, stale saves,
field validation and actual loopback HTTP host/origin/token checks. The browser
suite starts the real debug executable with `--settings-preview <temporary-file>`;
that explicit preview starts no keyboard hooks and changes no autostart setting.
It tests real file saves, retained conflict drafts, malformed-file repair,
keyboard focus, light/dark phone/desktop layouts and WCAG 2.2 AA rules.

The complete `mise run check` remains the merge gate. The native Windows keyboard
smoke and macOS permission prompts/tap recovery need their supported desktop
platforms; compilation or a browser test does not establish those native states.

## 2026-12-07: Undo during typing

- Pause (Ctrl+F12 on macOS) restores a known automatically switched word before Space, without erasing or sending a delimiter.
- Further letters remain as typed until the word ends. Count the Undo against the complete restored word at that boundary; the existing second-Undo exception rule applies.
- If the visible word is no longer known to match the switched text, do not rewrite it. A reset or deletion of the entire word abandons the pending Undo count.
- Acceptance: immediate restore, continued typing, second complete-word exception, mixed or unknown layout rejection, reset and deletion, and unchanged finished-word Undo.

### 2026-12-07 Undo and Convert after Enter or Tab type nothing

- **Why** Undo or Convert after Enter erased the word plus the Enter and typed both again. In a chat Enter had already sent the message, so the retyped word and Enter sent a second message. After Tab the focus sat in the next field, so the Backspaces erased text there.
- **Rule** after a word that Enter or Tab ended, Undo and Convert switch the layout and learn as before, and type nothing. The second Undo still makes the word an exception, and Convert of a short word still adds it to `fix_words`. After Space and after a sign they work as before.
- **Changes**
  - `langflip-core/src/undo.rs`: `Fix::for_end_key` keeps only the layout switch when the end key was not Space.
  - `langflip/src/windows/manual.rs`, `langflip/src/macos/keyboard.rs`: each fix of Undo and Convert goes through `for_end_key`.
- **Docs** README, `docs/features.md`, `docs/user-flows.md`, CHANGELOG, TODO.md.

### 2026-12-07 Langflip sets its hooks again after Windows drops them

- **Why** Windows removes a low-level hook whose call runs past `LowLevelHooksTimeout`, often while the PC is busy, and tells no one. Langflip then stopped fixing words until a restart, with no sign.
- **Rule** each call of the keyboard or mouse hook marks the time. On a focus or window change and on each layout read, Langflip compares that mark with the last input time Windows reports (`GetLastInputInfo`). Input more than 1 s newer than the last hook call means the hooks are gone, so Langflip removes both and sets them again. An admin window in front skips the check, since its keys pass the hooks unseen.
- **Changes**
  - `langflip/src/windows/watchdog.rs`: the hook handles, the time mark, `set_hooks` and `check_hooks`, and a test of the time rule with a wrapping clock.
  - `langflip/src/windows/startup.rs`: sets the hooks through `set_hooks`.
  - `langflip/src/windows/hooks.rs`, `focus_hooks.rs`, `polling.rs`: mark each hook call and run the check.
- **Limits** a lost hook comes back at the next focus change: a click into another field or a switch to another window. Keys typed before that get no fix. The decision log notes each reset.
- **Docs** `docs/features.md`, `docs/architecture.md`, CHANGELOG, TODO.md.

### 2026-12-14 Windows autostart task serialization

- **Why** the Windows autostart module mixes registry and process calls with the Task Scheduler XML and its encoding.
- **Change** move the task document and UTF-16LE encoding into `autostart/task.rs`. Keep the Run key, task name, XML, repetition and process calls unchanged.
- **Checks** retain the escaping test and check the byte order mark, Unicode text and the sign-in repetition without starting a task.
- **Docs** update the architecture and changelog.

## Russian case conversion

The forward keyboard mapping uses the fixed Russian alphabet for uppercase
letters: the contiguous а–я range maps to А–Я and ё maps to Ё. Digits remain
unchanged; English mapping, Shift and Caps Lock semantics remain identical.
The regression test compares all 43 keys in both layouts and every Shift/Caps
Lock combination against the previous Unicode conversion. The release-mode
lookup benchmark compares mixed-case and uppercase Russian samples using the
median of seven alternating measurement pairs; CI runs it with the other lookup
benchmarks.

## Dictionary search ranges

Exact and prefix searches use a contiguous range indexed by the first UTF-8
byte, split further for Cyrillic characters. The dictionary keeps its sorted
words, shared offsets, and duplicate frequency selection. Empty prefixes still
match any nonempty dictionary; unknown characters keep their original lookup
semantics. The extra index costs 1,532 bytes per dictionary. The release-mode
`dictionary_bucket_lookup_benchmark` compares the full binary search with the
indexed search over identical English and Russian hit, prefix and miss queries.
