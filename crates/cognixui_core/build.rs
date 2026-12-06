// We can use `std::process:Command` here because this is invoked within a build script,
// _not_ within the Cognix binary (where it could cause a terminal to temporarily flash on
// Windows).
#![allow(clippy::disallowed_types)]
#![allow(semicolon_in_expressions_from_non_local_macros)]

use cfg_aliases::cfg_aliases;

fn main() {
    cfg_aliases! {
        macos: { target_os = "macos" },
        native: { not(target_family = "wasm") },
    }
}
