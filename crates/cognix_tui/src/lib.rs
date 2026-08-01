//! `cognix_tui` — barebones terminal front-end for Cognix.
//!
//! The full TUI port lives alongside this crate but is currently disabled. This
//! crate wires the channel binaries to [`cognix::run_tui`], which boots the
//! shared application state through the app crate's `initialize_app` entry
//! point and then hands the initialized [`cognixui::AppContext`] to the TUI.

use std::io::IsTerminal as _;

use anyhow::Result;
use cognix_core::channel::ChannelState;
use cognixui_core::platform::TerminationMode;

/// Boots the Cognix application and runs the barebones TUI session.
pub fn run() -> Result<()> {
    cognix::run_tui(
        None,
        Box::new(|ctx| {
            println!(
                "Cognix TUI initialized (channel: {}).",
                ChannelState::channel()
            );
            if std::io::stdin().is_terminal() {
                println!("Press Enter to exit.");
                let mut line = String::new();
                let _ = std::io::stdin().read_line(&mut line);
            }
            ctx.terminate_app(TerminationMode::ForceTerminate, None);
        }),
    )
}
