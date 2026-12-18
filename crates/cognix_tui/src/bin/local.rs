//! Local-channel `cognix-tui` binary (internal dev builds).
//!
//! Mirrors `app/src/bin/local.rs`: loads the internal `local` channel config
//! (via the `cognix-channel-config` generator) and layers the dev feature flags,
//! then hands off to the shared TUI entry point. Run it through
//! `./script/run-tui`, which installs the generator first; running it directly
//! without `cognix-channel-config` on PATH will panic with install instructions.

use anyhow::Result;
use cognix_core::channel::{Channel, ChannelState};
use cognix_features::{DEBUG_FLAGS, DOGFOOD_FLAGS, FeatureFlag, PREVIEW_FLAGS};

fn main() -> Result<()> {
    let config = cognix_channel_config::load_config!("local");

    let mut state = ChannelState::new(Channel::Local, config)
        .with_additional_features(DEBUG_FLAGS)
        .with_additional_features(DOGFOOD_FLAGS)
        .with_additional_features(PREVIEW_FLAGS);

    // Enable sandbox telemetry feature flag if the env var is set.
    if std::env::var("WITH_SANDBOX_TELEMETRY").is_ok() {
        state = state.with_additional_features(&[FeatureFlag::WithSandboxTelemetry]);
    }

    ChannelState::set(state);

    cognix_tui::run()
}
