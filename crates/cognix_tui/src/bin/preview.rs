//! Preview-channel `cognix-tui` binary.
//!
//! Mirrors `app/src/bin/preview.rs`: loads the `preview` channel config and
//! enables the preview feature flags (plus forced login), then hands off to the
//! shared TUI entry point.

use anyhow::Result;
use cognix_core::channel::{Channel, ChannelState};
use cognix_features::{FeatureFlag, PREVIEW_FLAGS};

fn main() -> Result<()> {
    ChannelState::set(
        ChannelState::new(
            Channel::Preview,
            cognix_channel_config::load_config!("preview"),
        )
        .with_additional_features(PREVIEW_FLAGS)
        .with_additional_features(&[FeatureFlag::ForceLogin]),
    );

    cognix_tui::run()
}
