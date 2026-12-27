# Architecture

Langflip is a Cargo workspace with 2 crates and a model file. It has no server. Its one network call is the Windows update check in `update.rs`, to the GitHub releases API, with no typed text.

```mermaid
flowchart TB
    subgraph app[crates/langflip]
        W[windows.rs: hooks, SendInput]
        M[macos.rs: event tap, CGEvent]
        T[tray.rs: menu]
        S[settings.rs: settings.toml]
    end
    subgraph core[crates/langflip-core]
        E[Engine: word buffer, Undo]
        D[decide.rs: keep or fix]
        L[layout.rs: key to letter]
        MO[model.rs: triples, dictionaries]
    end
    F[(model/langflip.model)]
    W --> E
    M --> E
    E --> D --> L
    D --> MO
    F -. embedded at build .-> MO
```

## Modules

- **`langflip-core::layout`** key positions named after US keys, and the letters each layout puts on them. Static tables for US QWERTY and Russian ЙЦУКЕН. Key-to-letter lookup indexes the table directly; a compile-time check keeps the key order aligned. Reverse character-to-stroke indexes are derived from the same table at compile time, avoiding a scan for each character when reading text before the caret.
- **`langflip-core::model`** reads `langflip.model`: per language an alphabet, a table of letter-triple log probabilities and a dictionary.
- **`langflip-core::decide`** compares the word as typed with the same keys in the other layout.
- **`langflip-core::Engine`** the word buffer, the last word for Undo and the manual fix, `keep_words` and `fix_words`.
- **Undo** `langflip-core/src/undo.rs` restores a known active switched word and defers the exception count until its delimiter.
- **`langflip::windows`** `WH_KEYBOARD_LL` and `WH_MOUSE_LL` hooks, `SetWinEventHook` for window and focus changes, `SendInput` for the fix. A 250 ms timer reads the layout for the tray icon for 2 s after each key, click or focus change, then stops. Windows sends no event to another process when a window switches its layout. `watchdog.rs` marks each hook call and compares it with `GetLastInputInfo` on each layout read and each focus or window event. Input more than 1 s past the last hook call means Windows dropped the hooks after a timeout, and `set_hooks` sets both again.
- **`langflip::autostart`** Windows autostart: the Run key, and a Task Scheduler task through `schtasks.exe` for when Explorer skips the Run key. `autostart/task.rs` generates the task document and UTF-16 bytes without starting a process.
- **`langflip::macos`** a session `CGEventTap`, `CGEvent` posts for the fix, Text Input Sources for the layout.
- **`langflip::tray`** the tray icon and menu, shared by both systems.
- **`langflip::log`** the Windows decision log in `%LOCALAPPDATA%\Langflip\langflip.log`, 1 MB, then `langflip.old.log`. Key counts, app names and decisions, never letters.
- **`langflip::update`** on Windows, a thread that asks GitHub for the newest `langflip-v*` release with `ureq`, then swaps the exe with `self-replace` and restarts Langflip.
- **`langflip::dialog`** the Windows task dialog for the update question and the welcome, looked up in Common Controls 6 at run time.
- **`langflip::welcome`** on Windows, the dialog of the first start, on a thread of its own so the hooks keep their messages.
- **`langflip::exceptions`** on Windows, the window with both word lists, on a thread of its own. Save sends the lists over a channel and posts `WM_APP_LISTS` to the main thread, which saves `settings.toml` and updates the engine.
- **`langflip::theme`** on Windows, lets the tray menu follow a dark system theme through uxtheme.
- **`langflip::show`** on Windows, the `--show` start of the shortcuts. A second copy signals the event `LocalLangflipShow` and quits. The running copy waits on the event on its own thread and opens `settings.toml`.
- **`langflip::settings`** `settings.toml` in the user's app data folder.
- **`crates/langflip/build.rs`** writes the name, publisher, version and a manifest into `langflip.exe`. The manifest asks for Common Controls 6 and Per Monitor V2 DPI awareness. The Windows build helper stamps Cargo with the Sydney calendar version; the build script decodes the four-part release label and embeds it as `LANGFLIP_VERSION`.

## The path of a key press

```mermaid
sequenceDiagram
    participant K as Keyboard
    participant H as Hook
    participant E as Engine
    participant Q as Main loop
    participant A as App in front
    K->>H: key down (scan code or Mac key code)
    alt letter key
        H->>E: key(Stroke, layout of the app)
        E-->>H: Fix or nothing
        alt Fix
            H-->>A: swallow the key
            H->>Q: post the fix
            Q->>A: Backspaces, text as Unicode, end marker
            Q->>A: switch the layout
        else nothing
            H-->>A: pass the key
        end
    else Space, Enter, Tab
        H->>E: end_word(layout of the app)
        E-->>H: Fix or nothing
        alt Fix
            H-->>A: swallow the key
            H->>Q: post the fix
            Q->>A: Backspaces, text as Unicode, end key, end marker
            Q->>A: switch the layout
        else nothing
            H-->>A: pass the key
        end
    end
```

1. The hook gets the key and maps its scan code (Windows) or key code (macOS) to a key position. Both follow the physical key, so the layout in use doesn't change the mapping.
2. A letter key goes into the buffer with its Shift and Caps Lock state. A digit without Shift goes in too, and types the same in both layouts. From the 4th letter the engine asks `decide_prefix`, and the hook swallows the key when a fix comes back. The fix types it in the other layout. One such fix per word.
3. Space, Enter or Tab ends the word. The engine asks `decide`, unless the word already switched, and the hook swallows the end key when a fix comes back. A sign key ends it too, through `Engine::sign`: `-`, `=`, `\`, `/` and a digit with Shift. `layout::Sign` knows the sign each layout types on that key, and the fix types the sign of the new layout in place of the swallowed key.
4. The fix goes out as tagged events: Backspaces, the text as Unicode, the end key if there is one, an end marker. The hook lets tagged events through.
5. Keys the person presses before the end marker comes back wait in the hook and replay after it. On Windows they replay with an end marker of their own, and keys pressed meanwhile wait behind it. A replayed key that starts a fix of its own holds the keys replayed after it until that fix is typed. They wait up to 500 ms more for the window to take the new layout, on a timer, so the hook keeps running. Until the window reports the new layout, the engine reads its keys in that layout. A Windows fix whose end marker hasn't come back after 1 s, such as one typed while the tray menu was open, lets them go.
6. On Windows the hook runs again inside a tray call that waits on Explorer, while the state is in use. The pending flag and the held keys sit outside the state, so keys still wait behind a fix. A key the engine missed that way leaves the word as typed until its end key, since a fix would erase too few letters. Releases and modifier-only presses bypass the engine borrow after the replay gate. The caret wake-up and hook-health check use a retryable state borrow that does not mark a key as missed. Actual missed input and context-changing callbacks keep the conservative reset.

## The decision

1. The typed word in `keep_words`: keep.
2. The typed word in `fix_words`, at any length: fix. Shift+Pause on a word under 3 keys (`SHORT_KEYS`) and the exceptions window fill it.
3. Fewer than 4 letters (digits don't count), no score:
   - **Dictionary** fix when the swapped word of 3 keys or more is in its dictionary and the typed one isn't. `ytn` turns into «нет», `ьз3` into `mp3`.
   - **Frequency** fix when the swapped word is `SHORT_GAP` (2.0) Zipf more frequent than the typed one. A word of 2 or 3 letters needs a Zipf of `SHORT_ZIPF` (3.0), a word of 1 letter needs to be in the dictionary. `z` turns into «я», `пше` into `git`.
4. The typed word in the dictionary of its layout: keep, unless the swapped word is a dictionary word `KNOWN_GAP` (3.0) Zipf more frequent.
5. Score the typed word and the swapped word: mean log probability per letter from the letter triples, with start and end marks.
6. Fix when the swapped word is in its dictionary and scores higher, or scores higher by `THRESHOLD` (1.0).
7. A trailing key that is punctuation in the current layout (`hello,`) is also tried apart from the word. A trailing key that is a letter here and punctuation in the other layout (`руддщю`) is tried apart from the word too, and turns with it into "hello.". A word as typed that the model knows, such as «шею», keeps its last letter.
8. A frequency pick comes after a dictionary or score pick, so `ufk.` turns into «галю» and not into «гал.».

While the word is typed, `decide_prefix` judges the keys so far:

1. Fewer than 4 letters, a last key that is punctuation in the current layout, or typed letters that start a word of the dictionary or of `keep_words`: wait.
2. The swapped letters start no dictionary word of the other layout: wait.
3. Score both without the end mark. Switch when the swapped letters score higher by `PREFIX_GAIN` (1.0).

A word that was on screen before the caret gets no decision:

1. The engine holds the keys of that word in front of the new ones, with its layout. Backspace right after Space gives it the last word. On Windows `caret.rs` reads up to 40 characters before the caret within the focused editor through UI Automation, on its own thread 40 ms after a click, a sign, a shortcut or a focus change, and `layout::word_before` turns the last word into keys.
2. New keys stay as typed, in either layout. The engine still holds the word, so they don't get judged as a word of their own.
3. Windows checks the live foreground window before processing a keystroke. A new window clears the old word and pending layout expectation once, so a later notification for the same window preserves its first word. Focus notifications apply only to the foreground window. Within it, Windows uses the focus and first-key timestamps to decide whether to preserve the fresh word.
4. A ready caret response is applied before the next letter, sign or delimiter even if its wake-up message is still queued. A focus interruption can request an immediate read that only confirms a tracked candidate in the still-focused element. The delayed read can also adopt existing text. A repeated focus reset retains a bounded longer candidate that still requires an exact caret suffix to recover.
5. A reset in the same window keeps the dropped word with the text it has on screen. When the text before the caret still ends with that word, `continue_word` brings it back as it was, keys typed since then included. Chromium apps send a focus event in the middle of a word, and this keeps the word open to a decision.

Right after a fix, `Engine::reject` takes Backspace or Ctrl+Z (Cmd+Z) as a no: the word as typed joins `keep_words`. After a switch while typed, the whole word joins once it ends. `take_lists_changed` tells the platform layer to save `keep_words` and `fix_words`. The fixed word stays in `fix_word` past `reset`, so a focus event inside the same window doesn't end Ctrl+Z. A key, Undo, Convert or `forget_context` on a Windows window change clears it.

## The model file

At runtime the alphabet maps ASCII and the main Cyrillic range directly to the model's character codes. Other alphabet characters retain a hash lookup. Code zero remains reserved for word boundaries; missing characters still receive the same unknown-character penalty. The model file format and scores do not change.

`scripts/build_model.py` builds `model/langflip.model` from the `wordfreq` lists: the top 200,000 words per language train the triples, the top 100,000 of 4 letters or more form the dictionary. Words of 2 and 3 letters join it from a Zipf frequency of 4.5, words with digits such as `mp3` from 3.0, and the one letter words come from a list in the script (`a`, `i`; «а», «в», «и», «к», «о», «с», «у», «я»). Words of 1 to 3 letters outside the dictionary go to a second list from a Zipf of 1.0, for their frequency only.

| Part                               | Format                                                                           |
| ---------------------------------- | -------------------------------------------------------------------------------- |
| magic                              | `LFM2`                                                                           |
| per language, English then Russian | 2-byte tag `en` or `ru`                                                          |
|                                    | u32 length and the alphabet in UTF-8                                             |
|                                    | (alphabet + 1)³ little-endian f32 log probabilities, index 0 marks the word edge |
|                                    | u32 length and the dictionary: a word, a tab and its Zipf times 10 per line      |
|                                    | u32 length and the short words outside the dictionary, in the same lines         |

`model/testset.tsv` holds 10,000 dictionary words and 10,000 rarer words per language for `mise run eval`.

## Outside services

- **GitHub API** on Windows Langflip asks `api.github.com` for the releases of `workbench-soft/workbench-soft.github.io` once a day, with no token. It sends only its version in the User-Agent.
- **PyPI** `mise run model` downloads the `wordfreq` package.

## CI secrets

Each secret below sits in the GitHub Actions secrets of this repo.
`.github/secret-rotation.json` holds how to make a new value, and the
`rotate-secrets` skill stores it without an agent seeing it.

| Secret           | Where a new value comes from                             | After a change                                                     |
| ---------------- | -------------------------------------------------------- | ------------------------------------------------------------------ |
| `RELEASES_TOKEN` | <https://github.com/settings/personal-access-tokens/new> | Revoke the old token once every repo of the group has the new one. |

- **Shared values** `RELEASES_TOKEN`, `PLAY_SERVICE_ACCOUNT_JSON` and
  `CLOUDFLARE_API_TOKEN` hold one value across the studio repos. The account
  list sits in `docs/accounts.md` of the `workspace` repo.

## Decisions

The choices that shape Langflip, the most costly to undo first.

### Language and crate split: Rust, a core crate and an app crate

- **Picked** a Cargo workspace. `langflip-core` holds the layouts, the model and the decision with no OS code. `langflip` holds the hooks, the tray and the settings for each system.
- **Why** the org stack puts CLI tools and heavy work in Rust. The hook decides inside its callback, so the code has to answer in microseconds with no garbage collector pause. The core tests run on any OS, and CI checks the macOS build from Windows.
- **Trade-off** each system gets its own layer written against raw APIs: the `windows` crate on Windows, `objc2` and `core-graphics` on macOS. A fix in one layer has to be made again in the other.
- **Rejected**
  - **C#** the org rules forbid new C# code, and it would cover Windows only.
  - **One crate** the decision code would mix with OS calls, and its tests would need the OS they were written on.
- **Cost to undo** high. A switch rewrites both crates.

### Key capture: low level hooks inside the Langflip process

- **Picked** `WH_KEYBOARD_LL` and `WH_MOUSE_LL` on Windows, a session `CGEventTap` on macOS. Both run in Langflip's own process.
- **Why** a low level hook sees each key in every app without loading code into other processes. The hook can swallow a key, which a fix needs.
- **Trade-off** Langflip can't see keys in elevated windows unless it runs as admin. On macOS the person has to grant Accessibility and Input Monitoring access.
- **Rejected**
  - **A hook DLL in other processes** the spec rules it out. A DLL would load into each app, with a 32 bit and a 64 bit build to keep.
  - **An input method (TSF on Windows, an input source on macOS)** the person would have to pick Langflip as the layout, in place of the Russian and English layouts it reads. This reason is a guess, since no source records the rival.
- **Cost to undo** high. Each platform layer starts again.

### Decision model: letter triples and a dictionary from wordfreq

- **Picked** per language, a table of letter triple log probabilities and a dictionary. `scripts/build_model.py` builds both from the `wordfreq` word lists.
- **Why** a lookup in the triple table takes microseconds, so the hook answers inside its callback. `mise run eval` measured at most 0.08% false fixes and 1.6% (English) to 3.8% (Russian) misses at a threshold of 1.0.
- **Trade-off** a rare word whose first letters start a word of the other language can switch early. Undo puts it back.
- **Rejected**
  - **Dictionary only** a word outside the dictionary would stay wrong. The score catches it.
  - **A score for words under 4 letters** a string of 1 to 3 letters scores too noisily. Short words go by the dictionary and by word frequency from `wordfreq`.
- **Cost to undo** medium. A new model touches `decide.rs`, `model.rs`, the build script and the model file format.

### The fix: tagged Unicode events

- **Picked** the fix sends Backspaces, then the word as Unicode text, then an end marker. Each event carries the Langflip tag, so the hook lets it through. Keys typed during a fix wait in the hook and replay after the marker.
- **Why** Unicode text comes out right whatever layout the window has at that moment. The tag keeps Langflip from judging its own keys.
- **Trade-off** keys typed during a fix wait up to 500 ms for the layout switch to land, and an app that never reports it delays them that long. A fix that gets stuck, such as one typed while the tray menu is open, needs a 1 s timeout to let the held keys go.
- **Rejected**
  - **Switch the layout, then replay the scan codes** a window takes up to 100 ms to take the new layout. Keys sent before that would come out in the old one.
- **Cost to undo** medium. Both platform layers send the fix.

### Layout mapping: static tables

- **Picked** static tables for US QWERTY and Russian ЙЦУКЕН. The hook turns a key into a position named after the US key, and the core looks up the letter in each table.
- **Why** Langflip supports 2 fixed layouts, and the tables give the same letters on Windows and macOS. The spec made this change from the first plan.
- **Trade-off** other layouts don't work. On the macOS `Russian` layout (not `Russian - PC`) the `ё` key sits elsewhere, so `ё` words may miss.
- **Rejected**
  - **`ToUnicodeEx` and `UCKeyTranslate`** the system calls would read any layout. Each system answers in its own way, and the core tests would need the OS.
- **Cost to undo** medium. The tables, the key mapping and the tests change.

### Distribution: a bare exe on GitHub Releases and a local install script

- **Picked** the release workflow publishes `langflip.exe` in the public `workbench-soft.github.io` repo. `mise run install` and `Langflip.cmd` build it and install it in `%LOCALAPPDATA%\Programs\Langflip`, with shortcuts and an entry in Settings, Apps.
- **Why** the org ships releases from the public site repo. An install in the user's folder needs no admin rights.
- **Trade-off** the exe is unsigned, so SmartScreen warns on the first run. No macOS build ships, since that needs a Mac runner.
- **Rejected**
  - **Run from `target`** the autostart path would point into the repo.
  - **Mac App Store** its sandbox blocks input to other apps.
- **Cost to undo** low. The release workflow and the install scripts change.

### Self update: the GitHub releases list, ureq and self-replace

- **Picked** a thread asks the GitHub releases list of `workbench-soft.github.io` with `ureq`, picks the newest `langflip-v*` tag with an `.exe`, and `self-replace` swaps the running exe. A task dialog asks first, on the update thread.
- **Why** the exe is the whole install, so a swap in place is the whole update. The site repo holds the releases of every app, so `releases/latest` would name another app.
- **Trade-off** no signature check, only HTTPS and the asset size. `ureq` adds rustls and its root certificates to the exe.
- **Rejected**
  - **`self_update`** pulls `reqwest` and expects one app per repo.
  - **WinHTTP by hand** more unsafe code than the two crates.
  - **A dialog on the main thread** its modal loop would drop the fix messages the keyboard hook posts.
- **Cost to undo** low. `update.rs`, `dialog.rs` and 3 lines in `windows.rs`.

### Model storage: built into the exe

- **Picked** the build embeds `model/langflip.model` in the binary. Each language keeps a sorted word list to check whether typed letters start a word.
- **Why** one file to install, with no model to lose or mismatch. The sorted list loads in about 20 ms.
- **Trade-off** a new model needs a new build.
- **Rejected**
  - **A set of every word start** it took 0.4 s to build at each start, so the sorted list replaced it.
  - **A model file next to the exe** the install would have a second file to keep in step with the code.
- **Cost to undo** low. `model.rs` reads the bytes either way.

### Settings: a tray menu and a TOML file

- **Picked** `tray-icon` draws the tray icon and menu on both systems. The rest sits in `settings.toml` in the app data folder.
- **Why** the spec swapped a Tauri settings window for the tray menu and a file in the first version. One tray code serves Windows and macOS.
- **Trade-off** the app exclusion list has no screen. The person edits the file.
- **Rejected**
  - **A Tauri settings window** a web view and a second UI stack for a few switches.
  - **Native tray code per system** `Shell_NotifyIcon` and `NSStatusItem` would mean 2 menus to keep in step.
- **Cost to undo** low. Only `tray.rs` and `settings.rs` change.

### Layout switch on Windows: `WM_INPUTLANGCHANGEREQUEST`

- **Picked** Langflip posts `WM_INPUTLANGCHANGEREQUEST` to the window in focus. After a tray double click it waits until that window is back in front.
- **Why** Windows keeps one layout for all windows. A request to the window in front switches it for the rest.
- **Trade-off** the request has to wait for the window to come back in front, up to 0.5 s.
- **Rejected**
  - **`ITfInputProcessorProfileMgr::ActivateProfile` with `TF_IPPMF_FORSESSION`** it returned OK and changed no window.
- **Cost to undo** low. One function in `windows.rs`.

### Menu languages: rust-i18n

- **Picked** `rust-i18n` builds the strings of `locales/app.yml` into the binary, and `sys-locale` gives the system language. The `language` key of `settings.toml` overrides it, and the Language submenu writes that key.
- **Why** the org rules name `rust-i18n` for Rust, and each app ships 9 languages.
- **Trade-off** a new system language shows after the next start, since Langflip reads it once.
- **Rejected**
  - **Fluent** a second translation tool for a job the org rules already give to `rust-i18n`.
- **Cost to undo** low. The strings file, `language.rs` and the Language submenu in `tray.rs`.

### Dark tray menu on Windows: uxtheme ordinal 135

- **Picked** at start Langflip calls `SetPreferredAppMode(AllowDark)` from `uxtheme.dll` by its ordinal, then `FlushMenuThemes`. Windows 10 builds before 1809 skip it.
- **Why** a Win32 popup menu draws light unless the app opts in, and `tray-icon` doesn't opt in for its menu.
- **Trade-off** the call has no public name. Chromium, Firefox and `tao` rely on the same ordinal, so Microsoft keeps it working.
- **Rejected**
  - **A menu drawn by Langflip** owner-drawn items for 7 rows and 2 submenus, and the system look lost.
- **Cost to undo** low. `theme.rs` and one line in `windows.rs`.

### A second start from a shortcut: a named event

- **Picked** the shortcuts pass `--show`. A copy that finds the `LocalLangflip` mutex taken signals the auto reset event `LocalLangflipShow` and quits. The running copy waits on it on a thread of its own, and posts a message to its main thread, which opens the settings.
- **Why** a double click on the shortcut did nothing, while a dialog at each second start would show at each sign in, since the Run value and the sign in task both start Langflip.
- **Trade-off** a start without `--show` stays quiet, so a person who runs `langflip.exe` from its folder sees no sign.
- **Rejected**
  - **A dialog «Langflip is already running»** it would show at each sign in.
  - **A hidden window found with `FindWindowW`** one more window and window class for one message.
  - **Opening the tray menu** `TrayIcon::show_menu` opens it at the mouse pointer, away from the shortcut, and the menu closes once focus moves.
- **Cost to undo** low. `show.rs`, a few lines in `windows.rs` and the shortcut argument.

## Design snapshot

`design/vendor/wbs/` holds a read-only copy of the shared design tokens, guide
and component catalog. The settings page serves `tokens.css` and `web-button.css` from the binary and loads them in a low-priority CSS layer. `style.css` gives the shared button the colors of the system.
`mise run design-check` verifies the copy offline and refuses a new raw color.
The current product colors stay in `design/raw-values.json` as a baseline.
Plan and progress: [DF02-LANGFLIP-01](https://github.com/workbench-soft/agent-skills-private/blob/main/specs/design-distribution.md#df02-wave2--remaining-app-repositories).
