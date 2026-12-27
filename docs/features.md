# Features

## Fix the layout of a word

Langflip types a word again in the right layout while the person types it, and switches the layout for the rest of the word. When the first letters leave doubt, it waits for Space, Enter or Tab.

- **Where** in any app, from the moment Langflip runs.
- **First word after a window switch** on Windows, correction starts with the first key in the new window, even if its foreground notification arrives after that key.
- **After a busy moment** Windows drops the keyboard hook of an app that answers too slowly, and says nothing. Langflip sees input that missed its hooks and sets them again at the next focus or window change, or within 2 s while the person types.
- **Which words** any length, digits included, Russian ЙЦУКЕН or English US QWERTY.
- **While typed** from the 4th letter, once the typed letters start no dictionary word of their layout and the same keys in the other layout start one there and score higher.
- **Words under 4 letters** change on Space, Enter, Tab or a sign, when the other layout gives a word at least 100 times as frequent: `z` turns into «я», `yt` into «не», `пше` into `git`. A dictionary word of 3 letters still wins over a typed string that is no word: `ytn` turns into «нет».
- **Close calls** `c` and «с» differ less than that, so `c` stays. Shift+Pause on a word of 1 or 2 keys converts it and adds it to `fix_words`, and Langflip fixes it from then on.
- **Signs** `?`, `!`, `/`, `-`, `=`, `\` and the other digit signs end a word as Space does. A fix types the sign as the new layout gives it: `rfr&` turns into «как?», `ghbdtn/` into «привет.».
- **Digits** stay in the word: `ьз3` turns into `mp3`.
- **When it keeps a word** the word as typed is in `keep_words`, or in the dictionary of its layout and not 1000 times rarer than the other word.
- **Backspace or Ctrl+Z after a fix** the first key after a fix being Backspace, or Ctrl+Z (Cmd+Z on macOS), adds the word as typed to `keep_words` at once. The key still reaches the app. A focus event or a click inside the same window keeps this working. Another key, Undo or a switch to another window ends it.
- **Limits** a rare word outside the dictionary misses about 1.5% of the time in each language. About 1 rare word in 1000 typed right gets changed. About 1 rare short word in 100 typed right gets changed, such as `nj` into «то». `mise run eval` measures both.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Go on with a word

The person comes back to a word and types more letters onto it. Langflip leaves those letters as typed, in either layout.

- **Any layout** «при» plus «ятно» stays «приятно», «привет» plus `cndbt` stays «приветcndbt», «Windows» plus «ом» stays «Windowsом».
- **How it finds the word** Backspace right after Space brings the last word back, on both systems. On Windows a click, an arrow, a shortcut or a field change makes Langflip read the word before the caret through UI Automation.
- **A field change in the middle of a word** some apps, such as ChatGPT and other Chromium apps, report a focus change while the person types. When the text before the caret still ends with the word being typed, Langflip goes on with it and judges it at its end.
- **Empty fields** On Windows the first word starts at the edge of the editor. Text above the field cannot set its language.
- **Late first letter** An empty result after a focus change gets up to 3 more checks. Only the tracked prefix can return.
- **Fast typing** when a focus change interrupts a tracked word, Langflip can confirm its beginning with an immediate caret read before the next key or delimiter.
- **Repeated focus changes** Windows retains a candidate prefix across focus events, restores it only when the current caret text confirms it, and uses ready reads before the next word decision. A key release or modifier alone cannot invalidate a tracked word. A busy caret notification or hook-health check also leaves the first word intact.
- **Delayed focus notifications** Windows keeps a fresh word when the focus changed before its first key but the notification arrived later, as can happen when opening a new chat. A real later focus change still resets it.
- **Delayed caret reads** Windows discards results from before a window change, word boundary or Backspace so earlier text cannot suppress a new word's correction.
- **Limits** apps without the UI Automation text pattern give no word, and the letters count as a new word. On macOS only Backspace after Space works.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Undo a fix

Pause on Windows, Ctrl+F12 on macOS, right after a fix. The word comes back as typed and the layout switches back. The second Undo of the same word puts it into `keep_words`, and Langflip leaves it as typed from then on. On a Mac keyboard F12 takes fn as well, unless the top row is set to standard function keys.

- **Limits** a word still being typed can be restored while its visible text is known. No delimiter is sent, and the exception count is updated when the restored word ends. After a finished word, Undo works only before the next key press, click or window switch.
- **After Enter or Tab** Enter may have sent a chat message and Tab moved the focus to the next field. So Undo and Convert after them type nothing: the layout switches back and the Undo still counts toward an exception.
- **Count** Langflip counts the first Undo in memory only. A restart sets it back to 0.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Convert by hand

Shift+Pause on Windows, Ctrl+Shift+F12 on macOS. Langflip converts the word being typed, or the last word, to the other layout. Short words convert too. On a Mac keyboard F12 takes fn as well, unless the top row is set to standard function keys.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Skip apps and fields

- **Excluded apps** `excluded_apps` in the settings file.
- **Password fields** skipped on Windows (fields marked protected) and on macOS (secure input).
- **Admin windows** on Windows, skipped unless Langflip itself runs as admin.

Spec: [layout-switcher](../specs/layout-switcher.md).

## The current layout on the icon

The tray icon shows `EN` or `RU` in navy on a holo foil tile, for the layout of the window in front. A click on the taskbar keeps the last app window. A layout other than these 2 shows the app icon alone.

- **Tooltip** its last line names the layout, such as `Layout: RU`, so a screen reader says it too.
- **Limits** a switch reaches the icon within 250 ms on Windows and 0.2 s on macOS. On Windows the icon reads the layout only for 2 s after a key, a click or a window change, so a switch another app makes on an idle PC shows at the next one.

Spec: [layout-switcher](../specs/layout-switcher.md).

## The app icon

A navy А and Я on an iridescent holo foil card with a diagonal shine. Windows shows it on `langflip.exe`, the desktop and Start menu shortcuts and in Settings, Apps.

- **Source** `crates/langflip/assets/icon.svg`. Both rounds of drafts sit in `design/icons/`.
- **Tray** the tray shows the layout in navy on the same foil.
- **Limits** macOS has no app bundle yet, so it shows no app icon.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Pause with a click

A left click on the tray icon turns fixing off, and the whole icon turns grey with the layout letters kept. The next click turns it on. The tooltip says which state Langflip is in.

- **Limits** the pause waits 0.5 s after the click, in case a second click makes it a double click.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Switch the layout with a double click

A double click on the tray icon switches the layout between Russian and English. Any other layout turns English.

- **Windows** the click puts the taskbar in front, so Langflip brings back the window that was in front and switches its layout. The icon shows that window's layout, not the taskbar's. The new layout stays in the other windows too, as with the Windows hotkey.
- **macOS** switches the current input source.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Welcome on the first start

The first start on Windows shows a dialog: Langflip is on, Pause undoes a fix, Shift+Pause converts a word by hand, and a click or a right click on the icon by the clock turns fixing off or opens the menu. It also says to drag the icon out from under the ^ arrow.

- **Once** it shows when `settings.toml` doesn't exist yet. Deleting the file shows it again.
- **Limits** Windows only. On macOS the first start asks for access instead. A build from source skips it.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Install on Windows

A double click on `Langflip.cmd` in the repo builds Langflip and installs it for the current user.

- **Shortcuts** `Langflip.lnk` on the desktop and in the Start menu. They start `langflip.exe --show`. While Langflip runs, a double click on one opens the structured Settings page. The Run value and the sign in task start Langflip with no argument, so a sign in opens no window.
- **Installed apps** Langflip shows in Settings, Apps with its version and an Uninstall button.
- **Uninstall** stops Langflip and removes the program folder, the shortcuts and the autostart. `settings.toml` stays.
- **Limits** needs mise and the Rust toolchain. The release download has no installer.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Update from GitHub

On Windows Langflip asks GitHub for a newer release a minute after it starts, then about once a day. A newer one brings a dialog with its version and size, and the buttons Update and Later.

- **Update** downloads the new exe, checks its size and the SHA-256 GitHub lists for it, swaps for the running one and restarts Langflip. The settings stay. When the swap worked and only the restart failed, a note says the new version starts at the next sign-in, and the old copy keeps running until then.
- **Later** stays quiet about that version until the next start.
- **Offline** a missing connection or a GitHub error shows no sign. Langflip asks again an hour later.
- **Limits** a build from source with the Cargo version, such as `cargo run`, skips the check. macOS has no release, so it has no check.

Spec: [self-update](../specs/self-update.md).

## Start at login

The first start turns on start at login, with no question.

- **Windows** a `Langflip` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Each start rewrites the path, so a moved `langflip.exe` still starts.
- **Windows backup** Explorer can skip a Run value at sign in. A `Langflip` task in the Task Scheduler starts Langflip at sign in too, then each minute for 15 minutes. A start with either one in place writes both again.
- **Quit** a Quit from the tray in the first 15 minutes after sign in lasts up to a minute. Later it lasts until the next sign in.
- **macOS** `~/Library/LaunchAgents/com.workbenchsoft.langflip.plist`. macOS shows a "Background item added" notice once.
- **Limits** unchecking Start at sign in turns it off for good. Deleting `settings.toml` makes the next start count as the first again.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Tray menu

A right click on the icon opens it.

- **Fix the layout** fixing on or off, the same as a left click on the icon.
- **Start at sign in** start at login on or off.
- **Exceptions (N)** Edit the lists at the top opens the exceptions window. Below it sit the words in `keep_words`. A click on a word removes it, and Langflip fixes it again.
- **Language** picks the language of the menu and the tooltip: System language, or English, Русский, Deutsch, Français, Español, 中文, 日本語, 한국어, Norsk bokmål. Each language shows under its own name, and a check marks the current one. The menu changes at once, and `settings.toml` keeps the choice.
- **Open the settings** opens named controls for correction, language, app exclusions and both word lists. Language names declare their own language for assistive technology. Save confirms success or keeps the draft with an error. Advanced opens `settings.toml` for manual editing.
- **Quit** quits.
- **Access keys** each item has an underlined letter on Windows: F, S, E, L, O and Q in English. Windows shows the line once the menu opens from the keyboard, or always when the setting to underline access keys is on.
- **Theme** on Windows the menu follows the light or dark theme of the system, and it stays sharp on a scaled screen.
- **System language** the default. The menu and the tooltip speak the system language when it is English, Russian, German, French, Spanish, Chinese, Japanese, Korean or Norwegian, and English otherwise. A new system language shows after the next start.

Spec: [layout-switcher](../specs/layout-switcher.md), [menu-languages](../specs/menu-languages.md).

## Exceptions window

Tray menu, Exceptions, Edit the lists. One window on Windows holds both lists side by side.

- **Leave as typed** `keep_words`. Langflip doesn't change these words.
- **Always fix** `fix_words`. Langflip fixes these words at their end, at any length.
- **Many at once** a word per line, or words split by spaces. A pasted list adds them all. Deleted lines leave the list.
- **Save** writes both lists to `settings.toml` and updates the tray menu. Cancel or Esc drops the changes. A second click on the menu item brings the open window to the front.
- **macOS** the item opens the structured Settings page with both word lists.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Decision log

On Windows Langflip writes what it decided to `%LOCALAPPDATA%\Langflip\langflip.log`, with the local time: the app in front, the key count of each word, each fix, why a word was dropped, and the place in the code of a crash. Send it along with a bug report.

- **Limits** at 1 MB the log moves to `langflip.old.log`, so the two stay under 2 MB. It holds no letters you typed. macOS writes no log yet.

Spec: [layout-switcher](../specs/layout-switcher.md).

## Settings file

`%APPDATA%\Langflip\settings.toml` on Windows, `~/Library/Application Support/Langflip/settings.toml` on macOS.

| Key             | Meaning                                                                  |
| --------------- | ------------------------------------------------------------------------ |
| `enabled`       | fixing on or off                                                         |
| `excluded_apps` | executable names on Windows (`wow.exe`), app names on macOS (`Terminal`) |
| `keep_words`    | lowercase words to leave as typed                                        |
| `fix_words`     | lowercase words, as typed, to fix at their end                           |
| `language`      | the menu language, such as `de`. No key follows the system language      |

- **Limits** a file with a mistake in it stays as it is. Langflip runs on the defaults and saves no change until the file reads again.

Spec: [layout-switcher](../specs/layout-switcher.md).
