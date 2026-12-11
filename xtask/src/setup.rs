//! `cargo xtask setup`: installs the private-name git hooks and creates
//! `formsim.local.toml` from its template.

use std::path::PathBuf;

use crate::Result;
use crate::local;
use crate::util::{git, workspace_root};

/// Text that marks a hook as installed by FormSim.
pub const HOOK_MARKER: &str = "formsim-hook";

/// The hooks, by file name. Git for Windows runs them with its own `sh`.
pub const HOOKS: &[(&str, &str)] = &[
    (
        "pre-commit",
        "#!/bin/sh\n\
         # formsim-hook: installed by `cargo xtask setup`.\n\
         # Blocks commits whose files or file names contain a private name.\n\
         exec cargo xtask deny-scan --staged\n",
    ),
    (
        "commit-msg",
        "#!/bin/sh\n\
         # formsim-hook: installed by `cargo xtask setup`.\n\
         # Blocks commit messages that contain a private name.\n\
         exec cargo xtask deny-scan --file \"$1\"\n",
    ),
];

/// The folder git runs hooks from; shared by all worktrees of the repository.
pub fn hooks_dir() -> Result<PathBuf> {
    Ok(PathBuf::from(git(&[
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "hooks",
    ])?))
}

/// Entry point of `cargo xtask setup`.
pub fn run(args: &[String]) -> Result {
    if let Some(arg) = args.first() {
        return Err(format!("`setup` takes no arguments (got `{arg}`)"));
    }

    let dir = hooks_dir()?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    for (name, body) in HOOKS {
        let path = dir.join(name);
        if let Ok(existing) = std::fs::read_to_string(&path)
            && !existing.contains(HOOK_MARKER)
        {
            return Err(format!(
                "{} exists and was not installed by FormSim. Merge it with this hook by hand:\n{body}",
                path.display()
            ));
        }
        std::fs::write(&path, body)
            .map_err(|e| format!("could not write {}: {e}", path.display()))?;
        println!("installed the {name} hook: {}", path.display());
    }

    match local::load() {
        Ok(config) => println!("found {}", config.file.display()),
        Err(_) => {
            let root = workspace_root();
            let target = root.join(local::FILE_NAME);
            if target.exists() {
                println!(
                    "{} exists but cannot be used yet; `cargo xtask doctor` says why",
                    target.display()
                );
            } else {
                std::fs::copy(root.join(local::TEMPLATE_NAME), &target)
                    .map_err(|e| format!("could not create {}: {e}", target.display()))?;
                println!(
                    "created {} from {}: fill in the paths for this machine",
                    target.display(),
                    local::TEMPLATE_NAME
                );
            }
        }
    }
    println!("Next: run `cargo xtask doctor`.");
    Ok(())
}
