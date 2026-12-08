# Native accessibility

## Scope

Langflip authors Windows tray menus, the exceptions editor and its welcome and
update dialogs. macOS authors its tray menus; the external settings-file editor
is platform-owned. Preserve keyboard correction and all existing behavior tests.
An absent browser frontend does not remove the native accessibility requirement.

## Windows audit

Run independent asynchronous `is accessible` native cases against the actual
rendered process with Microsoft's pinned Axe.Windows engine. Keep every enabled
rule, fail empty/failed scans and retain its full reports. Add native UI Automation
checks for names, roles, selected state, complete control bounds and keyboard
focus. An assembly-wide guard must reject a new native test suite without its
dedicated unskipped audit and require a completed scan for each audit case.
Enumerate every declared data row before execution. A filtered, skipped or
inconclusive matrix row cannot be covered by another passing row in its suite.
Exercise the inventory guard with empty, missing, duplicate, repeated and
undeclared completion controls before running the Windows matrix.

Each case launches an owned debug fixture before Langflip loads personal settings,
installs a keyboard hook, checks updates or registers autostart. The fixture must
call the same production menu/dialog/editor builders with made-up in-memory data;
it must not replace visible controls. Its parent owns and closes only that process.
Unexpected arguments, absent windows and unfinished startup fail the test.

Exercise empty and populated exceptions, enabled and paused tray menus, the words
and language submenus, welcome, update available, update failure and the restart
notice after a successful swap. Both Windows colour preferences remain required.
Use a disposable GitHub-hosted runner for theme changes, restore its original
values in cleanup, and never change the
person's desktop theme. Preserve existing Rust tests and macOS compilation.

## Limits and delivery

Axe.Windows validates the actual Windows UI Automation tree. It does not establish
pixel contrast or macOS assistive-technology acceptance. Record its exact engine,
operating system and rendered scenes, with screenshots and complete diagnostics.
Any unsupported measurement or unrun native platform remains explicit.

Before merge, pass repository lint/tests, Windows native checks and the macOS
compile on the exact head. Then verify main and the normal release. The new
Windows installation still follows `AGENTS.md`: auto mode must leave the existing
Langflip process alone and record `mise run install` in `TODO.md` for the person.

## Sources

- [Windows accessibility testing](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing).
- [Native menu control patterns](https://learn.microsoft.com/dotnet/framework/ui-automation/ui-automation-support-for-the-menuitem-control-type).
- [Axe.Windows automation API](https://github.com/microsoft/axe-windows/blob/v2.4.2/docs/AutomationReference.md).
- [Axe.Windows 2.4.2 package](https://www.nuget.org/packages/Axe.Windows/2.4.2).
- [Workspace native rollout contract](https://github.com/workbench-soft/workspace/blob/main/specs/frontend-accessibility.md).

## First hosted native evidence

PR 72 at `e49bd237` executed all 162 scene, locale and theme rows on Windows.
None passed: the exception editor did not expose the expected Edit control;
task dialogs retained an unresolved localized control type; menus reported
engine failures and an unresolved language selection state. These remain red.
The first artifact held only the TRX because the test host used another working
directory for native reports. Use an explicit absolute owned output directory
and capture raw UIA properties, supported patterns and screenshots on every
failure before process teardown. This follow-up changes evidence collection;
it does not reclassify engine results or retry a failed audit.

## Retained Windows evidence

The next exact head `53adb78e` retained 829 artifact entries, including complete
engine reports, screenshots and raw native trees. The multiline Win32 Edit fields
actually expose the Document role and Text pattern. Readiness and keyboard checks
must recognize that native shape and still require both fields, resolved writable
state, bounds, names and the same Tab order. The menu fixture now uses the actual
tray icon's owned native window; its extra visible test window previously added a
System menu item to the language inventory.

The unchanged engine also reports menu/separator naming failures and unresolved
TaskDialog control-type, pattern and system-menu findings. They remain failing;
these fixture corrections neither exclude native nodes nor change any rule result.

## Real keyboard navigation

The retained `ea7ea60f` Windows run still timed out on all 36 exception-editor
rows before scanning. The raw trees kept the first field focused. Replace posted
keyboard messages with paired native `SendInput` events on the disposable runner.
Before each Tab, prove the focused native control, foreground root and live process
belong to the fixture. Refuse held modifiers or Tab; do not release another
process's keys. A partially delivered pair must release its own Tab and preserve
both the input failure and any cleanup failure.

The editor's private window class must reserve `DLGWINDOWEXTRA` and use
`DefDlgProcW` for unhandled messages. This provides the default dialog navigation
used by its existing `IsDialogMessageW` loop. Keep the actual two fields, Save and
Cancel order, the two-second focus deadline, and every Axe.Windows result.
Cross-platform input-layout and failure-path checks do not prove native behavior;
the complete Windows matrix must rerun before this correction is accepted.

- [Private dialog class requirements](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-defdlgprocw).
- [Native input delivery and existing key state](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendinput).

## Full native matrix evidence at 2c236939

Run [47923969804](https://github.com/workbench-soft/langflip/actions/runs/47923969804)
retained all 180 Axe.Windows 2.4.2 reports, including the 36 exception-editor
scenes that previously timed out. The independent UIA and Tab checks reached
scanning in every case. No scene passed the full acceptance gate.

The four menu scenes report 18 instances of each of the menu structure,
menu keyboard-focusability, menu name/control-type duplication and separator
name/control-type duplication findings across the matrix. The two exception
scenes report localized window control type and system-menu focusability
findings plus scrollbar-name duplication. The welcome and update dialogs
report localized window control type, text Value pattern and system-menu
focusability findings. The failed-update and restart-notice scenes additionally
contain an empty offscreen Text node without a valid rectangle in all 36
reports for those two scenes. Pass a null optional content pointer rather than
an empty string pointer to TaskDialogIndirect when there is no detail text.
Keep the nonempty text and all scanner rules unchanged. A pointer regression
checks both cases; fresh Windows evidence must establish the actual UIA result.
No remaining platform-control findings are classified away or treated as passes.

## Latest complete native evidence at 9bd8526e

[Run 47932449332](https://github.com/workbench-soft/langflip/actions/runs/47932449332)
retained [180 complete reports](https://github.com/workbench-soft/langflip/actions/runs/47932449332/artifacts/16108459680).
Every scene reached the engine; zero passed the complete acceptance gate.
Parsed every `el.snapshot` in the retained A11yTest archives and counted
all non-Pass leaf results, not just the first exception in the runner log.

| Engine rule category                  | Non-Pass instances | Affected scenes                     |
| ------------------------------------- | -----------------: | ----------------------------------- |
| Name repeats localized control type   |                216 | menus, exception editors            |
| Keyboard focusability                 |                180 | all ten scenes                      |
| Name includes control type            |                144 | menus                               |
| Unexpected Value pattern              |                144 | welcome, update dialogs             |
| Localized control type                |                108 | exception editors, welcome, updates |
| Menu child structure                  |                 72 | four menu scenes                    |
| Offscreen invalid rectangle           |                 36 | update failed, restart              |
| Named element without valid rectangle |                 36 | update failed, restart              |

The previous null optional-content-pointer repair did not remove the last two
findings. Do not count it as a verified UI fix. Use raw tree, native provider
and screenshot evidence to distinguish app-authored elements from Windows
standard-control behavior. Preserve the scanner's fail-closed policy; no
rule exemptions or conversion of uncertainty to pass. Full native acceptance
and macOS/normal delivery checks remain required.

## Update notice recovery details candidate

[Run 47989087847](https://github.com/workbench-soft/langflip/actions/runs/47989087847)
retained all 180 reports at `b693f64f`. Both update-notice scenes still exposed
an empty offscreen native ContentText node in all 36 reports. Split the existing
localized sentences into a headline and nonempty recovery details without
changing their wording, version substitution, buttons or update behavior.
The actual Windows fixture must prove one named, visible, bounded ContentText
control for both notice scenes. Keep all engine findings and other native
acceptance requirements unchanged; the full Windows run is still required.

## Verified update notice correction at 804ae919

[Run 47994554924](https://github.com/workbench-soft/langflip/actions/runs/47994554924)
retained 180 complete engine reports in artifact 16139260141. All 36 raw
UIA trees of the failed-update and restart-notice states contain exactly
one ContentText node with a nonempty localized name, positive dimensions
and IsOffscreen=false. The former 72 invalid empty-content findings are
absent in the complete engine reports. This is verified scoped recovery UI
improvement, not native conformance. Across all reports, 504 engine failure
results (status 2), 360 status-3 results and two status-4 results remain;
no rule is exempted. They concern stock menu/window semantics, Value
patterns on TaskDialog text, naming and two offscreen inconsistencies.
Run the required normal Rust/lint/settings/macOS checks as well on #72;
the previously skipped ordinary check must not be counted as passed.
