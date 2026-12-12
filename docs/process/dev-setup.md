# Developer setup

How to set up a Windows machine for FormSim development. Steps 1 and 2 are enough to build
and test FormSim. Step 3 is for machines that work with the project's private data: the
owner's computers and the agent sessions that run on them.

`cargo xtask doctor` checks everything below and prints a fix for anything missing.

## 1. Tools

- **Git for Windows** and the **GitHub CLI**; sign in with `gh auth login`.
- **Visual Studio Build Tools** with the "Desktop development with C++" workload, for the
  MSVC linker.
- **Rust** through [rustup](https://rustup.rs). FormSim builds with the MSVC toolchain:
  ```text
  rustup set default-host x86_64-pc-windows-msvc
  ```
  `rust-toolchain.toml` pins the Rust version; rustup installs it the first time cargo runs
  in the repository.
- **cargo-deny**, the licence and advisory check: `cargo install cargo-deny --locked`.
- **Node.js** and **Backlog.md**, the task board: `npm install -g backlog.md`.
- **Claude Code**, as the VS Code extension or the CLI. The first time it opens the
  repository, trust the folder. Then install the project's plugins for this repository. The
  committed `.claude/settings.json` enables them, but each machine must install them, and the
  VS Code extension does not ask: without the install they fail silently. In the repository
  root:
  ```text
  claude plugin install superpowers@claude-plugins-official --scope project
  claude plugin install pr-review-toolkit@claude-plugins-official --scope project
  claude plugin list
  ```
  `claude plugin list` must show both as enabled. A project-scope install belongs to the
  folder it was made in, so a new clone needs it again. Start a new session (or type
  `/reload-plugins`) to load them. In the VS Code extension the `claude` program is
  `~\.vscode\extensions\anthropic.claude-code-<version>-win32-x64\resources\native-binary\claude.exe`.

## 2. Clone

Clone outside any synced folder (Dropbox, OneDrive): syncing breaks git, and only the
private folder is synced.

```text
gh repo clone JonssonLogic/FormSim
cd FormSim
git config user.email <id>+<login>@users.noreply.github.com
cargo xtask check
```

The noreply address (from github.com/settings/emails) keeps your own email address out of
the public history.

## 3. Private folder and hooks

The private folder holds what must never enter the repository: the deny-list of private
names, private models, private reference runs, paper PDFs and the private validation log.
It is synced between the owner's computers and is never inside the repository.

```text
cargo xtask setup
```

This installs two git hooks and creates `formsim.local.toml` from
`formsim.local.example.toml`. Git ignores `formsim.local.toml`. Set `private.dir` in it to
the private folder, add any optional local paths under `[paths]`, then run:

```text
cargo xtask doctor
```

### What the hooks do

- `pre-commit` scans the staged files, both their content and their names, against the
  deny-list. `commit-msg` scans the commit message.
- A report gives the file, the line and the deny-list line, never the matched text, so the
  names do not spread through logs.
- The check fails closed: without `formsim.local.toml` or the deny-list it blocks the
  commit.
- Agent worktrees have no copy of `formsim.local.toml`, so the hooks fall back to the copy
  in the main working tree. The environment variable `FORMSIM_LOCAL_CONFIG` names a file
  explicitly.
- Never bypass the hooks with `--no-verify`.

Pull-request texts, issues and comments do not pass through git. Scan their text before
posting it:

```text
cargo xtask deny-scan --file <path>
```

`cargo xtask deny-scan --tracked` scans every tracked file; the doctor runs it too.

### Private folder layout

| Folder or file | Content |
|---|---|
| `deny-list.txt` | The private names, one case-insensitive regular expression per line |
| `references/` | Earlier reference material used to set FormSim's defaults |
| `devref/` | Private developer reference runs and their provenance notes |
| `models/` | Private models, for local runs only |
| `papers/` | Paper PDFs fetched through the library |
| `validation/` | The private validation log |
