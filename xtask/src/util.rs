//! Small helpers shared by the commands.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Result;

/// The workspace root: the folder that holds the top-level `Cargo.toml`.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one level below the workspace root")
        .to_path_buf()
}

/// The `cargo` that runs this xtask, so every step uses the pinned toolchain.
pub fn cargo() -> Command {
    let program = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(program);
    command.current_dir(workspace_root());
    command
}

/// Runs `git` in the workspace root and returns its standard output as bytes.
pub fn git_bytes(args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .args(args)
        .current_dir(workspace_root())
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

/// Runs `git` in the workspace root and returns its trimmed standard output.
pub fn git(args: &[&str]) -> Result<String> {
    let bytes = git_bytes(args)?;
    Ok(String::from_utf8_lossy(&bytes).trim().to_string())
}

/// Runs a program and returns its trimmed standard output, or an error message.
///
/// On Windows, programs installed by npm are `.cmd` shims, which only `cmd` can start.
pub fn tool_output(program: &str, args: &[&str]) -> Result<String> {
    let mut command = if cfg!(windows) && program == "backlog" {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(program);
        c
    } else {
        Command::new(program)
    };
    let output = command
        .args(args)
        .current_dir(workspace_root())
        .output()
        .map_err(|e| format!("`{program}` was not found ({e})"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first = stderr.lines().next().unwrap_or("").trim();
        return Err(format!("`{program} {}` failed: {first}", args.join(" ")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
