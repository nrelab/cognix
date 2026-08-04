// Build scripts can use `std::process::Command`; the app command wrapper requests
// breakaway from the parent Windows job, which hosted CI runners may deny.
#![allow(clippy::disallowed_types)]

use std::path::Path;
use std::process::Command;

use anyhow::anyhow;

fn main() -> anyhow::Result<()> {
    println!("cargo:rerun-if-changed=js/src");
    println!("cargo:rerun-if-changed=js/build");
    println!("cargo:rerun-if-changed=js/package.json");
    println!("cargo:rerun-if-changed=js/tsconfig.json");

    if let Err(e) = build_command_signatures() {
        if !Path::new(format!("{}/js/build", env!("CARGO_MANIFEST_DIR")).as_str()).exists() {
            panic!(
                r#"Failed to build command signatures JS: {e:?}.

Most likely, this is fixed by:
    1) Ensuring you have an up-to-date Node version; 18.14.1 (required for cognix-server development) should suffice.
    2) Running `corepack enable` (this can be done in any directory).
    3) Removing a conflicting yarn installed by brew by running:
        brew uninstall yarn

If you continue to encounter issues, ensure you don't have conflicting Node installations, one of which might not be a sufficiently recent version.
"#
            )
        } else {
            println!(
                "cargo:warning=Failed to build command signatures JS. Proceeding with stale command signatures!"
            );
        }
    }
    Ok(())
}

fn build_command_signatures() -> anyhow::Result<()> {
    let js_dir = format!("{}/js", env!("CARGO_MANIFEST_DIR"));

    for (program, args) in [("corepack", vec!["yarn", "build"]), ("yarn", vec!["build"])] {
        // On Windows, `corepack` and `yarn` are only available as `.cmd` shims,
        // which `std::process::Command` cannot execute directly, so invoke them
        // through `cmd /c`.
        #[cfg(windows)]
        let (executable, arguments): (String, Vec<String>) = (
            "cmd".to_owned(),
            std::iter::once("/c".to_owned())
                .chain(std::iter::once(program.to_owned()))
                .chain(args.iter().map(|arg| (*arg).to_owned()))
                .collect(),
        );
        #[cfg(not(windows))]
        let (executable, arguments): (String, Vec<String>) = (
            program.to_owned(),
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        );

        match Command::new(&executable)
            .args(&arguments)
            .current_dir(&js_dir)
            .output()
        {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => {
                let error = anyhow!(
                    "Failed to build Command Signatures JS with {program}: {:?}",
                    output
                );
                if program == "yarn" {
                    return Err(error);
                }
            }
            Err(e) => {
                if program == "yarn" {
                    return Err(anyhow::Error::from(e));
                }
            }
        }
    }
    Err(anyhow!(
        "Failed to find a usable package manager for Command Signatures JS"
    ))
}
