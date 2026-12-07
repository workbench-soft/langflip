//! Windows: low-level keyboard and mouse hooks in this process, `SendInput` for the fix.
//!
//! The hooks run on the main thread. A hook decides at once and posts the fix to the same
//! thread's message loop, so the hook returns before Windows times it out.

mod imports;
use imports::*;
mod constants;
use constants::*;
mod state;
use state::*;
mod thread_state;
use thread_state::*;
mod state_new;

mod startup;
pub use startup::run;
mod instance;
use instance::*;
mod polling;
use polling::*;
mod actions;
use actions::*;
mod switching;
use switching::*;
mod configuration;
use configuration::*;
mod key_map;
use key_map::*;
mod hooks;
use hooks::*;
mod word_state;
use word_state::*;
mod keyboard;
use keyboard::*;
mod manual;
use manual::*;
mod fixes;
use fixes::*;
mod replay;
use replay::*;
mod focus_hooks;
use focus_hooks::*;
mod foreground;
use foreground::*;
mod watchdog;
use watchdog::*;
mod process;
use process::*;
mod layouts;
use layouts::*;
#[cfg(test)]
mod tests;
