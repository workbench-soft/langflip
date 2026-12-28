# Platform parity

This initial scoped record covers the shared Settings language picker. Other features still need a parity inventory.

- Settings language selection: shared local web form on Windows and macOS.
- Language metadata on all nine native language names: shared form source on Windows and macOS; runtime verification pending.

The browser regression checks option language metadata and selection. Actual platform screen-reader pronunciation remains a separate acceptance check.

- Delayed caret read invalidation: Windows only; macOS does not perform asynchronous UI Automation caret reads. Windows regression coverage added; runtime verification pending.
- Delayed focus notification handling: Windows only (WinEvent and keyboard timestamps). macOS does not use WinEvent. Native Windows reproduction remains a separate acceptance check.
- Repeated Windows focus recovery and ready caret dispatch: Windows-specific events and UI Automation; the shared engine validates the candidate. macOS already skips key releases and does not use UI Automation. Native browser verification pending.
- Busy caret notifications and hook-health checks: Windows only; both defer work without dropping tracked input. Actual missed keys and context changes retain their reset. Native browser verification pending.
- Windows retries an empty read after focus interrupts typing. macOS does not use this worker.
- Editor boundaries apply to both Windows caret reads. macOS does not use UI Automation.
- First word after switching windows: Windows binds each key to the current foreground window, even before a WinEvent arrives. macOS uses the frontmost application. Native Windows browser verification pending.
- Early confirmation of a tracked word after editor focus changes: Windows UI Automation only. Native Windows browser verification pending.

- Windows and macOS use explicit word list edits. Undo, deletion and conversion affect only the current text.
