use super::*;

/// Marks the events Langflip sends, so the hook lets them through. "LF" and a kind.
pub(super) const TAG_OWN: usize = 0x4C46_0001;
/// The last event of a fix. Keys held during the fix replay once it arrives.
pub(super) const TAG_END: usize = 0x4C46_0002;
/// A held key sent again. The hook treats it as typing.
pub(super) const TAG_REPLAY: usize = 0x4C46_0003;
/// An unassigned virtual key, used only for the end marker. The hook swallows it.
pub(super) const VK_MARKER: u16 = 0xFF;

pub(super) const WM_APP_FIX: u32 = WM_APP + 1;
pub(super) const WM_APP_REPLAY: u32 = WM_APP + 2;
pub(super) const WM_APP_CARET: u32 = WM_APP + 3;
/// A start from a shortcut while this copy runs.
pub(super) const WM_APP_SHOW: u32 = WM_APP + 4;
/// The exceptions window saved its lists.
pub(super) const WM_APP_LISTS: u32 = WM_APP + 5;

pub(super) const POLL_MS: u32 = 250;
pub(super) const POLL_TICKS: u32 = 8;
pub(super) const SWITCH_TICK_MS: u32 = 20;
pub(super) const SWITCH_TICKS: u32 = 25;
pub(super) const STUCK_FIX: Duration = Duration::from_secs(1);
pub(super) const LAYOUT_WAIT: Duration = Duration::from_millis(500);
