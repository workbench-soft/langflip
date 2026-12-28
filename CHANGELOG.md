# Changelog

## Unreleased

- **Manual exceptions** Only words you save in Edit the lists become rules. Existing lists stay in place.

- **Slow editors** Windows gives the editor more time to confirm the first letter after a focus change.
- **First word in ChatGPT** Langflip on Windows now ignores page text before the message field.
- **Settings checks** each state of the settings page has its own accessibility test, in both themes and at two widths. CI fails when a new state lacks one.
- **Settings buttons** come from the shared design system, in the colors of the system.
- **Design system** The settings page takes its sizes and text weights from the shared tokens. The look stays the same.
- **Design system** Move the shared design snapshot to the approved revision `e984ef92`.
- **Design system** Pin the shared design snapshot and check it, with the raw-color baseline, in lint and the build.
- Confirm the start of the first word sooner when a Windows editor changes focus during typing.

- Keep the first word typed after opening or switching a Windows window, even when Windows reports the switch late.

- Restore Checks by pointing ShellCheck at the release scripts still in use.

- Publish the verified build after assembly. Checks reports diagnostics independently. See [REL02](https://github.com/workbench-soft/workspace/blob/main/specs/release-check-independence.md).

- **Settings security** reject duplicate HTTP host, origin and content-length headers before reading or applying a settings request.

- **First word in a new chat** keep the word when a background caret notification or hook-health check arrives during a busy Windows state borrow.

- **E2E** expose the real settings server browser journeys through `mise run e2e` and run that task in main Checks. Native keyboard smoke remains separate.

- **Checks** restore dictionary lookup benchmark formatting so regression and performance checks can run.

- **Word lookup** search only the dictionary range matching the first UTF-8 byte, or Cyrillic character, when checking words and prefixes. Word ordering, duplicate frequencies and matching rules stay the same.

- **Russian letter case** use the fixed Cyrillic alphabet for uppercase conversion instead of the general Unicode case lookup. Shift, Caps Lock and digits behave as before.

- **Install instructions** follow the latest published calendar version instead of a hard-coded release number.

- **Windows manifest version** use the same calendar version as the executable file and product metadata.

- CI pins mise-action v5.6.0 and the shared source-lines guard v2026.12.15.1.

- Record the exact Windows release and ChatGPT first-word smoke test still awaiting local confirmation.

- **Checks on fresh runners** keep the pinned lint tools installable when mise's embedded dependency resolver cannot resolve their package graph.

- **CI** run each lookup benchmark once, sequentially, so timing checks do not repeat or compete for CPU.

- Format the new caret recovery module declaration so Checks can run the regression tests.

- **First word in a new chat** recover the whole word across repeated focus notifications, consume ready caret replies before judging the next key, and ignore non-word events during a busy state borrow.

- **Build versions** use the Sydney calendar date for Cargo, Windows file details, local installs and releases, instead of a separate semantic version.

- **Caret word lookup** use a direct character-to-key index instead of scanning the keyboard table when reading existing text; preserve case and supported characters.

- **First word in a new field** keep newly typed keys when a Windows focus notification arrives late, without changing password-field protection.

- **Checks** restore word-scoring benchmark formatting without changing its measurements or test coverage.

- **Word scoring** use direct character codes for English and Russian letters, with the same model scores and unknown-character handling.

- **Key lookup** use direct indexing instead of scanning the keyboard table for every key. English and Russian mappings stay unchanged.

- **Settings recovery** pause correction and keep the known exceptions if the settings file disappears during a reload.

- **Lower dictionary memory** adjacent words share a single boundary offset instead of storing two per word. Word matching and frequencies stay unchanged.

- **First words after changing fields** discard outdated Windows caret reads so previous text cannot disable automatic correction of a new word.

- **CI** Format the Settings browser task without changing its commands or checks.

- **Faster Settings checks** download only the Chromium headless shell used by browser tests.

- Keep the Windows sign-in encoding regression test compatible with the current Rust lint checks.

- **Windows sign-in** the task document and its encoding can now be tested without creating a scheduled task. Sign-in behavior stays the same.

- Keep the Settings language accessibility regression and platform parity documentation compatible with repository formatting checks.

- Settings language names carry their own language codes so screen readers can choose the appropriate pronunciation.

- Show how to preview the Settings page with a disposable configuration file.

- **Release rerun test** the release test now reads the real release name, so it catches a rerun that would look up the wrong release.
- **Short words with punctuation** common English words such as `it.` no longer switch to Russian just because the punctuation key can type a Russian letter. Explicit fixes still apply.
- **Word checks in smaller files** the short-word and first-letters checks moved into files of their own. Langflip picks the same words as before.

- **Release finishes on a rerun** a Release that tagged the commit and then failed to publish now publishes on a rerun or the next run. A tag counts as shipped only once its public release exists.
- **After an update** a swap that worked with a restart that failed no longer says the update failed. A note says the new version starts at the next sign-in.
- **Keeps working after a busy moment** Windows drops the keyboard hook of an app that answers too slowly, and Langflip stopped fixing until a restart. Langflip now notices and sets its hooks again at the next click into a field or window change.
- **Undo after Enter or Tab** Undo and Convert after a word that Enter or Tab ended switch the layout back and type nothing. A chat no longer gets the word sent a second time, and a form keeps the text of the next field.
- **Current release checks** delayed callbacks cannot cancel a healthy retry or publish while current Checks are pending; release writes and publication recovery now have shell regression coverage.

- Open structured Settings with labeled controls, retained drafts, explicit save/conflict recovery and an Advanced file option.
- Pause visibly when settings are invalid or macOS keyboard access is missing; retry granted access without repeated prompts.

- **Short words by frequency** a word under 4 letters changes on Space when the other layout gives a far more frequent word: `z` turns into «я», `yt` into «не», `пше` into `git`.
- **Signs end a word** `?`, `!`, `/`, `-` and the other signs end a word as Space does, and come out in the new layout: `rfr&` turns into «как?».
- **English with a full stop** `руддщю` typed in Russian turns into "hello.".
- **Focus changes in Chromium apps** a word that such an app interrupts with a focus event still gets its fix.
- **Windows focus events** keep protected-field detection and release the native state values with the updated Windows bindings.
- **Windows compatibility** preserve caret text and task dialog callbacks with the new Windows bindings.
- **Exceptions window** Exceptions, then Edit the lists in the tray menu opens both lists on Windows. Paste many words at once or delete lines, then Save.
- **Ctrl+Z after a fix** makes the word an exception even when a click or a focus event in the same window came first.
- **Undo while typing** Pause restores an automatically switched word without sending Space; a second Undo of the same completed word makes it an exception.
- **Always fix** a word of any length in this list gets fixed at its end.

- **Short words** words of 1 or 2 keys stay as typed. Shift+Pause on such a word converts it and makes Langflip fix it from then on.
- **Exceptions** Backspace or Ctrl+Z (Cmd+Z on macOS) right after a fix makes the word an exception at once.
- **A word on screen** letters typed onto it stay as typed, in either layout.
- **No empty releases** a push that changes no file of the app since the last release, such as a `TODO.md` edit, builds and publishes no release.
- **Shortcuts** a double click on the desktop or Start menu shortcut while Langflip runs opens the settings file, in place of doing nothing. The start at sign in stays quiet. The tray menu items get access keys, so a letter picks an item once the menu is open.
- **Idle** Langflip sleeps while no one types or clicks. The tray icon reads the layout for 2 s after a key, a click or a window change, so an idle PC wakes Langflip about 0 to 10 times a minute in place of 900.
- **Start** the keyboard hook comes up about 40 to 120 ms sooner, since the autostart rewrite no longer waits in front of it.
- **Install** `mise run install` starts Langflip in its own folder, so the running copy no longer locks the checkout it came from.
- **First start** a dialog on Windows says Langflip is on, names Pause and Shift+Pause, and shows where the tray icon sits. The tray menu turns dark with a dark Windows theme and stays sharp on a scaled screen. The tooltip names the layout, for screen readers too.

- **Faster releases** the release build keeps its compiled crates between runs, installs only Rust, skips the lint tools in mise x and uses thin LTO, so a fix reaches the updater sooner.

- **Older runs stop on GitHub** a newer push to `main` cancels the Checks and the release build of the older commit through `concurrency`, with the local-ci page off too.

- **Typing** Space, Space, Backspace no longer turns the next word into the other layout. A word ended in a third layout, such as Ukrainian, no longer blocks the next fix. Keys typed fast during a fix no longer jump ahead of a fix one of them started.
- **Memory** Langflip holds about 5 MB less and loads its dictionary faster. The tray icons ship decoded, so the exe is 89 KB smaller.
- **Privacy** a typo in settings.toml no longer writes a kept word to langflip.log. A crash leaves its place in the code there, with no text.
- **Update dialog** the size uses a decimal comma in Russian, German, French, Spanish and Norwegian.
- **Docs** a Mac keyboard needs fn with F12 for Undo and Convert. The user flows name the English menu items. AGENTS.md fixes the install and privacy rules.
- **CI** the release build gets a read-only token and none in the build scripts. Lint adds actionlint, cargo-shear and the pre-push hook, macOS gets clippy, and Dependabot opens weekly update PRs.

- **Lint before the push** a pre-push hook runs `mise run lint`, so a lint or format error stays on the PC instead of failing Checks on `main`.

- **Updates** Langflip installs only an exe whose SHA-256 matches the one GitHub lists, over https only, and picks the Windows x64 exe by its exact name. A slow link gets 15 minutes to download, and a stalled one gives up after 30 s.
- **Settings** a settings.toml Langflip can't read stays as it is, and an edit by hand survives an Undo. Problems with the file go to langflip.log on Windows, with no words from it.
- **Typing** the keyboard hook no longer waits on the log file: lines go to a thread of their own.
- **Docs** the README says the update check talks to GitHub. AGENTS.md lists every check and settles the install rule in auto mode.
- **CI** Checks keep the compiled crates between runs, a docs only push gets its Markdown linted, and shellcheck reads release-gate.sh.

- **CI** a push of Markdown or docs only builds no release, where the build used to wait for Checks that skip it.
- **Docs** the README and the CI spec describe Release building beside Checks on GitHub runners.

- **CI** Release builds beside Checks again and publishes once they pass, through `release-gate.sh`. A failed Checks run cancels the build. No job waits on a runner for the other workflow.

- **CI** Release starts on `workflow_run` once Checks pass on `main`, one at a time. It no longer holds a PC runner while it waits, which starved Checks and timed releases out.

- **Parallel release builds** releases build beside checks after a push. Only publication waits for matching checks; open PRs hold no build.
- **CI** the Release workflow reads like the `repo-ci` template again, and the docs lose the agent rules and the keystore line pasted in by the CI rollout.

- **Updates** Langflip on Windows checks GitHub for a newer release at start and about once a day. A dialog offers it with Update and Later, and Update swaps the exe and restarts Langflip.
- **Agent rules** `AGENTS.md` holds the lessons of the past week: what fails for an agent here, and what it does instead.
- **Docs** the architecture page lists each CI secret, where a new value comes from and what breaks after a change.
- **CI** the release gate runs on a GitHub runner, since the repo is public.

- **CI** Release waits while a PR of an agent session is open, so the last merge of a batch releases them all.
- **Screenshots** the README shows a word fixed into Russian and one into English. `mise run demo` takes them again.
- **Docs** each heading of `docs/features.md` links its spec, and each feature that had no spec got one.
- **Markdown** markdownlint-cli2 lints the docs in `mise run lint`.

- **Agent docs** `AGENTS.md` states each rule with MUST, SHOULD or MAY.
- **Busy PC** letters typed right after a fix keep their order when the PC is slow, and the next word no longer flips back to the old layout.
- **Go on with a word** letters typed onto a word already on screen take that word's language. Langflip no longer switches them as if they started a new word. Backspace after Space brings the last word back, and on Windows a click or an arrow next to a word does too.
- **No English letters left in a word** a key Windows hands to Langflip while the tray icon changes no longer ends up in front of the fixed word. A word that missed a key stays as typed, and a key pressed during a fix waits for it.
- **Log** Langflip on Windows writes its decisions to `%LOCALAPPDATA%\Langflip\langflip.log`: key counts, the app in front, why a word was dropped. Your words stay out of it.
- **Language menu** the tray menu has a Language submenu. Pick System language or one of 9 languages, each under its own name, and the menu switches at once. Langflip remembers the choice.
- **Open source** the repo is public. Checks and Release run on GitHub Windows runners, and Checks runs on each PR too.
- **Backspace** the Backspaces a fix sends carry the scan code a real key sends, so apps that drop them no longer keep `ghbd` in front of «привет».
- **Releases** the Release workflow has its `RELEASES_TOKEN` secret and publishes again.
- **Start at sign in** on Windows a Task Scheduler task starts Langflip too, then each minute for 15 minutes. Langflip now starts when Explorer skips its Run key value after a reboot.
- **Docs** `docs/architecture.md` has a Decisions section: each choice, why it won, what it costs, the rivals and why they lost.
- **Lint and format** `mise run lint` checks the Rust with rustfmt and clippy, the Python with ruff, the scripts with shellcheck and shfmt, and the docs with oxfmt. `mise run check` runs it first.

- **Languages** the tray menu and tooltip speak the system language: English, Russian, German, French, Spanish, Chinese, Japanese, Korean or Norwegian. Other languages get English.
- **Tray icon** the tray shows a navy `EN` or `RU` on a holo foil tile, in place of the blue and red square. Off still turns it grey.
- **App icon** Langflip has an icon of its own: a navy А and Я on an iridescent holo foil card. The desktop and Start menu shortcuts and Settings, Apps show it.
- **Exceptions** a word becomes an exception after you undo its fix twice, not once. The tray menu lists the exceptions under «Исключения», and a click on a word removes it.
- **Install with a double click** `Langflip.cmd` in the repo builds Langflip, installs it and starts it. Langflip then sits on the desktop, in the Start menu and in Settings, Apps, with an Uninstall button.
- **Releases** a release built on the PC carries the Sydney date again. Before 11:00 in Sydney it got the day before.
- **Faster start** the language model loads in about 20 ms again. A sorted word list replaced the set of every word start, which took 0.4 s to build.
- **Settings kept** a `settings.toml` with a mistake in it stays as it is. Before, the next Undo or tray click saved the defaults over it. A crash while saving keeps the old file whole.
- **No crash on typing** Langflip no longer closes on Windows when you type while the tray icon changes.
- **Keyboard stays free** a fix typed while the tray menu was open could hold every key on Windows. A stuck fix now lets the keys go after 1 s.
- **Other apps' text** text a text expander types as characters no longer counts as your keys, and stays as typed when it arrives during a fix.
- **Manual fix** Shift+Pause (Ctrl+Shift+F12 on macOS) on a word being typed no longer adds a Space or Enter after it.
- **Credit** the file details of `langflip.exe` credit the wordfreq data of the model, CC BY-SA 4.0.
- **CI** the build jobs run on the PC's 2 heavy runners, so at most 2 Gradle or Cargo builds share it. 8 at once made a release take 50 minutes.
- **CI** `.github/secret-rotation.json` lists each Actions secret with its provider page, so the `rotate-secrets` skill renews them one at a time.

- **Install from source** `mise run install` builds Langflip and installs it on this PC in `%LOCALAPPDATA%\Programs\Langflip`, in place of the running copy.
- **Short words and digits** words of 1 to 3 letters change on Space when only the other layout gives a word: `z` turns into «я», `yt` into «не». Digits stay in the word, so `ьз3` turns into `mp3`.
- **Layout stays** the layout picked with a double click on the tray icon stays when you go to another window. Before, Windows could put the old one back.
- **Fix while typing** Langflip switches a word in the wrong layout from its 4th letter, as Punto Switcher does, and the rest of the word comes out in the right layout. Rare words it can't judge early still get fixed on Space.
- **Double click** a double click on the tray icon switches the layout between Russian and English. A single click now pauses after 0.5 s.
- **Layout on the icon** the tray icon shows `EN` on blue or `RU` on red for the window in front, and turns grey when fixing is off.
- **CI** the Rust build folder moved into the runner work folder, since Defender blocked a test exe under LOCALAPPDATA.
- **File details** `langflip.exe` shows its name, publisher and version in Explorer and Task Manager. Defender still flags the unsigned exe.
- **CI** runs on pushes to main only. PR runs are off, and the workflow says how to turn them back on.
- **CI speed** the checks and the release build into a folder that lasts between runs, so only changed crates compile again.
- **Download** each change on `main` publishes `Langflip-<version>-windows-x64.exe` in the workbench-soft.github.io releases.
- **Pause** a click on the tray icon turns fixing off and on. The right click opens the menu.
- **Autostart** Langflip starts at login from the first start, on Windows and macOS, with no question.
- **Fix the layout** a word of 4 letters or more typed in the wrong layout turns into Russian or English on Space, Enter or Tab, and the layout switches.
- **Undo** Pause (Ctrl+F12 on macOS) puts the last fixed word back and keeps it as typed.
- **Convert by hand** Shift+Pause (Ctrl+Shift+F12 on macOS) converts the last word.
- **Tray menu** turns fixing off, starts Langflip with Windows, opens the settings file.
- **macOS** the first build compiles for Apple Silicon. It has not run on a Mac yet.
