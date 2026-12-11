//! `cargo xtask doctor`: checks that this machine is ready for FormSim development.
//!
//! Each check prints `ok`, `warn` or `FAIL`, with a fix for anything that is not ok.
//! The command fails if any check fails; warnings do not fail it.

use std::path::Path;

use crate::deny::DenyList;
use crate::setup::{HOOK_MARKER, HOOKS, hooks_dir};
use crate::util::{git, tool_output, workspace_root};
use crate::{Result, deny, local};

#[derive(Default)]
struct Report {
    fails: usize,
    warns: usize,
}

impl Report {
    fn ok(&mut self, message: impl AsRef<str>) {
        println!("  ok    {}", message.as_ref());
    }

    fn warn(&mut self, message: impl AsRef<str>, fix: impl AsRef<str>) {
        self.warns += 1;
        println!(
            "  warn  {}\n        fix: {}",
            message.as_ref(),
            fix.as_ref()
        );
    }

    fn fail(&mut self, message: impl AsRef<str>, fix: impl AsRef<str>) {
        self.fails += 1;
        println!(
            "  FAIL  {}\n        fix: {}",
            message.as_ref(),
            fix.as_ref()
        );
    }
}

/// Entry point of `cargo xtask doctor`.
pub fn run(args: &[String]) -> Result {
    if let Some(arg) = args.first() {
        return Err(format!("`doctor` takes no arguments (got `{arg}`)"));
    }
    let mut report = Report::default();

    println!("Toolchain");
    toolchain(&mut report);
    println!("Tools");
    tools(&mut report);
    println!("Repository");
    repository(&mut report);
    println!("Private folder and hooks");
    private(&mut report);

    println!();
    if report.fails == 0 {
        println!("doctor: ready ({} warnings)", report.warns);
        Ok(())
    } else {
        Err(format!(
            "doctor: {} checks failed, {} warnings; the guide is docs/process/dev-setup.md",
            report.fails, report.warns
        ))
    }
}

fn toolchain(report: &mut Report) {
    let pinned = std::fs::read_to_string(workspace_root().join("rust-toolchain.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|t| {
            t.get("toolchain")?
                .get("channel")?
                .as_str()
                .map(String::from)
        });
    let Some(pinned) = pinned else {
        report.fail(
            "rust-toolchain.toml has no toolchain.channel",
            "restore it from git",
        );
        return;
    };
    match tool_output("rustc", &["-vV"]) {
        Ok(text) => {
            let field = |key: &str| {
                text.lines()
                    .find_map(|l| l.strip_prefix(key))
                    .map(str::trim)
                    .unwrap_or("?")
                    .to_string()
            };
            let (release, host) = (field("release:"), field("host:"));
            if release != pinned {
                report.fail(
                    format!("rustc is {release}, but rust-toolchain.toml pins {pinned}"),
                    "install rustup (https://rustup.rs) and run cargo from the repo, so the pin applies",
                );
            } else if cfg!(windows) && host != "x86_64-pc-windows-msvc" {
                report.fail(
                    format!(
                        "Rust {release} targets {host}; FormSim builds with the MSVC toolchain"
                    ),
                    "rustup set default-host x86_64-pc-windows-msvc",
                );
            } else {
                report.ok(format!("Rust {release} on {host}, as pinned"));
            }
        }
        Err(e) => report.fail(e, "install Rust with rustup: https://rustup.rs"),
    }
    for (tool, args) in [
        ("rustfmt", ["fmt", "--version"]),
        ("clippy", ["clippy", "--version"]),
    ] {
        match tool_output("cargo", &args) {
            Ok(v) => report.ok(v),
            Err(_) => report.fail(
                format!("{tool} is missing"),
                format!("rustup component add {tool}"),
            ),
        }
    }
}

fn tools(report: &mut Report) {
    match tool_output("cargo", &["deny", "--version"]) {
        Ok(v) => report.ok(v),
        Err(_) => report.fail(
            "cargo-deny is missing (licence and advisory check)",
            "cargo install cargo-deny --locked",
        ),
    }
    match tool_output("git", &["--version"]) {
        Ok(v) => report.ok(v),
        Err(e) => report.fail(e, "install Git for Windows: https://git-scm.com"),
    }
    match tool_output("gh", &["--version"]) {
        Ok(v) => {
            report.ok(v.lines().next().unwrap_or("gh"));
            if tool_output("gh", &["auth", "status"]).is_err() {
                report.fail("gh is not signed in to GitHub", "gh auth login");
            }
        }
        Err(e) => report.fail(e, "install the GitHub CLI: https://cli.github.com"),
    }
    match tool_output("backlog", &["--version"]) {
        Ok(v) => report.ok(format!("Backlog.md {v}")),
        Err(e) => report.fail(e, "install Node.js, then: npm install -g backlog.md"),
    }
}

fn repository(report: &mut Report) {
    let root = workspace_root();
    let synced = root.components().any(|c| {
        let name = c.as_os_str().to_string_lossy().to_lowercase();
        name == "dropbox" || name == "onedrive"
    });
    if synced {
        report.warn(
            format!(
                "the repository is inside a synced folder: {}",
                root.display()
            ),
            "clone it outside Dropbox/OneDrive; only the private folder is synced",
        );
    } else {
        report.ok(format!("repository at {}", root.display()));
    }
    match git(&["config", "user.email"]) {
        Ok(email) if email.ends_with("@users.noreply.github.com") => {
            report.ok("commits use a GitHub noreply address");
        }
        Ok(_) => report.warn(
            "commits use an email address that becomes public when pushed",
            "git config user.email <id>+<login>@users.noreply.github.com (see github.com/settings/emails)",
        ),
        Err(_) => report.fail("git user.email is not set", "git config user.email <address>"),
    }
}

fn private(report: &mut Report) {
    let config = match local::load() {
        Ok(config) => {
            report.ok(format!("local configuration: {}", config.file.display()));
            config
        }
        Err(e) => {
            report.fail(e, "cargo xtask setup, then fill in formsim.local.toml");
            hooks(report);
            return;
        }
    };
    if config.private_dir.is_dir() {
        report.ok(format!("private folder: {}", config.private_dir.display()));
    } else {
        report.fail(
            format!("private folder not found: {}", config.private_dir.display()),
            "set private.dir in formsim.local.toml to the synced private folder",
        );
    }
    match DenyList::load(&config.deny_list) {
        Ok(list) => {
            report.ok(format!("deny-list: {} rules", list.len()));
            match deny::scan_tracked(&list) {
                Ok((count, hits)) if hits.is_empty() => {
                    report.ok(format!("{count} tracked files contain no private names"));
                }
                Ok((_, hits)) => {
                    let message = deny::report(&hits).unwrap_err();
                    report.fail(
                        message,
                        "remove the private names at the places listed above",
                    );
                }
                Err(e) => report.fail(e, "run the doctor inside the FormSim git repository"),
            }
        }
        Err(e) => report.fail(
            e,
            "put deny-list.txt in the private folder, or set private.deny_list",
        ),
    }
    hooks(report);
    for (key, path) in &config.paths {
        if path.exists() {
            report.ok(format!("paths.{key}: {}", path.display()));
        } else {
            report.warn(
                format!("paths.{key} not found: {}", path.display()),
                "correct it in formsim.local.toml, or remove it if this machine lacks it",
            );
        }
    }
}

fn hooks(report: &mut Report) {
    let dir = match hooks_dir() {
        Ok(dir) => dir,
        Err(e) => {
            report.fail(e, "run the doctor inside the FormSim git repository");
            return;
        }
    };
    for (name, _) in HOOKS {
        let path = dir.join(name);
        if hook_installed(&path) {
            report.ok(format!("{name} hook installed"));
        } else {
            report.fail(
                format!("{name} hook missing: {}", path.display()),
                "cargo xtask setup",
            );
        }
    }
}

fn hook_installed(path: &Path) -> bool {
    std::fs::read_to_string(path).is_ok_and(|text| text.contains(HOOK_MARKER))
}
