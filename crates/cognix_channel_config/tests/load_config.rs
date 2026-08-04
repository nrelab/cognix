//! Compile-time coverage for the `load_config!` macro's non-bundled path.
//!
//! The function is never called, so the `cognix-channel-config` generator is
//! not invoked; this only verifies that the macro expands and type-checks.
//!
//! `load_config!` selects its embedded-config branch via the *caller's*
//! `release_bundle` feature; this test crate doesn't declare one.
#![allow(unexpected_cfgs)]

#[allow(dead_code)]
fn local_channel_config() -> cognix_core::channel::ChannelConfig {
    cognix_channel_config::load_config!("local")
}
