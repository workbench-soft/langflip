# User flows

## First start

1. The person runs `langflip.exe` (Windows) or `Langflip` (macOS).
2. On macOS the system asks for Accessibility and Input Monitoring access. The person allows both and starts Langflip again.
3. The tray icon shows the current layout in navy on a holo foil tile: `EN` or `RU`. Langflip writes `settings.toml` with the defaults and turns on start at login, with no question.
4. On Windows a dialog says Langflip is on, names Pause and Shift+Pause, and shows where the icon sits. The person presses OK.

```mermaid
flowchart LR
    A[Start Langflip] --> B{macOS?}
    B -- yes --> C[Allow Accessibility and Input Monitoring] --> D[Start again]
    B -- no --> W[Welcome dialog: keys and icon] --> E[Tray icon appears]
    D --> E
    style W fill:#d4edda,stroke:#28a745
```

## Install on Windows

1. The person double-clicks `Langflip.cmd` in the repo folder.
2. A console window builds Langflip and closes. On an error it stays open.
3. Langflip starts, and its icon appears on the desktop and in the Start menu.
4. To remove it, the person opens Settings, Apps and presses Uninstall next to Langflip.

## Open the shortcut while Langflip runs

1. Langflip runs in the tray, started at sign in.
2. The person double-clicks the Langflip shortcut on the desktop or in the Start menu.
3. The new copy sees the running one, asks it to show itself and quits.
4. The running copy opens `settings.toml` in the text editor, in front.

```mermaid
flowchart LR
    A[Double-click the shortcut] --> B[langflip.exe --show] --> C{Langflip runs?}
    C -- yes --> D[Signal the show event] --> E[Running copy opens settings.toml]
    C -- no --> F[Langflip starts in the tray]
```

```mermaid
flowchart LR
    A[Double-click Langflip.cmd] --> B[Build and install] --> C[Shortcuts and Apps entry] --> D[Langflip starts]
    C -. later .-> E[Settings, Apps, Uninstall] --> F[Folder and shortcuts removed]
```

## Update Langflip

1. A minute after the start, and about once a day, Langflip asks GitHub for its releases.
2. A newer release brings a dialog: «Langflip 2026.11.05.1 is out», the size in MB, Update and Later.
3. **Update** Langflip downloads the exe, swaps it in and restarts. The tray icon comes back in a few seconds.
4. **Later** the dialog stays away for that version until the next start.

```mermaid
flowchart LR
    A[Start or daily check] --> B{Newer release?}
    B -- no or offline --> A
    B -- yes --> C[Dialog: Update or Later]
    C -- Later --> A
    C -- Update --> D[Download and swap the exe] --> E[Langflip restarts]
```

## A word in the wrong layout

1. The English layout is on. The person types `ghb`.
2. The person presses `d`.
3. Langflip erases `ghb`, types «прив» and switches to Russian.
4. The person types the rest of the word, «ет», in Russian.
5. A word Langflip can't judge from its first letters gets the same fix on Space, Enter, Tab or a sign such as `?`. The sign comes out as the new layout gives it.

```mermaid
sequenceDiagram
    participant P as Person
    participant L as Langflip
    participant A as App
    P->>A: ghb
    P->>L: d
    L->>A: 3 Backspaces, «прив»
    L->>A: switch layout to Russian
    P->>A: ет and Space
```

When a new chat or input field opens on Windows, the person can begin typing immediately. A focus notification that arrives after the first key but occurred before it does not clear the new word. Actual later field changes and password fields retain their normal reset and protection. If the new editor changes its focus again while the first word is being typed, Langflip can recover the tracked prefix from a matching caret response before deciding the word. A busy caret notification or hook-health check alone does not discard the first word.

## Go on with a word

1. «привет» sits in the text, and the English layout is on.
2. The person clicks right after «привет», or presses Backspace right after its Space.
3. The person types `c`.
4. Langflip leaves `c` as typed. Letters typed onto a word on screen stay, in either layout.

```mermaid
sequenceDiagram
    participant P as Person
    participant L as Langflip
    participant A as App
    P->>A: click after «привет»
    L->>A: read the text before the caret
    P->>A: c
    Note over L: no fix on a word on screen
```

## Undo

1. Langflip just fixed a word the person meant as typed, such as `vtnf` meant as a code name.
2. The person presses Pause (Ctrl+F12 on macOS).
3. Langflip puts the word back and switches the layout back. Before Space, the person can keep typing; no Space is inserted, and the complete word is counted when it ends. After Enter or Tab, Langflip only switches the layout back, so a chat doesn't send the word twice.
4. The next time Langflip fixes the word again. A second Pause puts it back and adds it to the exceptions.
5. The word shows in the tray menu under Exceptions («Исключения» in Russian). A click on it there removes it.
6. Backspace or Ctrl+Z (Cmd+Z on macOS) as the first key after a fix adds the word to the exceptions at once. The key still does its job in the app. A click in the same window between the fix and the key changes nothing.

```mermaid
flowchart LR
    A[Fixed word] --> B[Pause] --> C{Second Undo of this word?}
    C -- no --> D[Word as typed, fixed next time]
    C -- yes --> E[Added to keep_words] --> F[Listed in the tray menu]
    F -- click --> G[Removed, fixed again]
```

## Edit the exceptions

1. The person right-clicks the tray icon, opens Exceptions and picks Edit the lists.
2. A window shows two lists: Leave as typed and Always fix.
3. The person pastes words, a word per line, or deletes lines.
4. Save writes both lists. The tray menu shows the new Leave as typed words at once.

```mermaid
flowchart LR
    A[Tray menu] --> B[Edit the lists] --> C[Paste or delete lines] --> D[Save] --> E[settings.toml]
```

## Convert by hand

1. The person typed `c` (too close in frequency to «с», so Langflip left it).
2. The person presses Shift+Pause (Ctrl+Shift+F12 on macOS).
3. Langflip converts it to «с» and switches the layout.
4. A word of 1 or 2 keys joins `fix_words`, and Langflip fixes it on Space from then on.

```mermaid
flowchart LR
    A[c and Space] --> B[Shift+Pause] --> C[«с»]
```

## Pause it

1. The person clicks the tray icon with the left button.
2. The icon turns grey and keeps the layout letters. Typing passes through untouched.
3. The next click turns fixing on, and the icon is in colour again.

```mermaid
flowchart LR
    A[Left click on the icon] --> B[Grey icon, no fixes]
    B -->|left click| C[Colour icon, fixes on]
```

## Switch the layout from the tray

1. The person double-clicks the tray icon.
2. The window they typed in comes back to the front with the other layout.
3. The icon shows `EN` or `RU` for the new layout.
4. Other windows they go to keep the new layout.

```mermaid
flowchart LR
    A[Double click on the icon] --> B[Last window back in front] --> C[EN turns RU, RU turns EN]
```

## Stop the autostart

1. The person right-clicks the tray icon.
2. The person unchecks Start at sign in («Запускать при входе» in Russian).
3. Langflip no longer starts at login, and later starts keep it off.

```mermaid
flowchart LR
    A[Right click on the icon] --> B[Uncheck Start at sign in] --> C[No start at login]
```

## Pick the menu language

1. The person right-clicks the tray icon.
2. The person opens Language and clicks a language, such as Deutsch.
3. The menu and the tooltip switch to that language at once.
4. Langflip saves `language = "de"` in `settings.toml`, and later starts keep it.
5. A click on System language puts the system language back.

```mermaid
flowchart LR
    A[Right click on the icon] --> B[Language] --> C{Pick}
    C -- a language --> D[Menu in that language] --> F[Saved in settings.toml]
    C -- System language --> E[Menu in the system language] --> F
```
