//! OSS-channel `cognix-tui` binary and `default-run` target.
//!
//! This is what bare `cargo run -p cognix_tui` builds, so it hand-builds a
//! production config and needs no internal `cognix-channel-config` generator
//! (mirrors `app/src/bin/oss.rs`). It is a console application (no GUI window,
//! no app bundle), so unlike the GUI binaries it sets no `windows_subsystem`
//! attribute and embeds no `Info.plist`.

use anyhow::Result;
use cognix_core::AppId;
use cognix_core::channel::{
    Channel, ChannelConfig, ChannelState, CognixConfig, CognixServerConfig,
};

fn main() -> Result<()> {
    let mut state = ChannelState::new(
        Channel::Oss,
        ChannelConfig {
            app_id: AppId::new("dev", "cognix", "CognixTui"),
            logfile_name: "cognix-tui.log".into(),
            server_config: CognixServerConfig::production(),
            cognix_config: CognixConfig::production(),
            telemetry_config: None,
            crash_reporting_config: None,
            autoupdate_config: None,
            mcp_static_config: None,
        },
    );
    if cfg!(debug_assertions) {
        state = state.with_additional_features(cognix_features::DEBUG_FLAGS);
    }
    ChannelState::set(state);

    cognix_tui::run()
}
