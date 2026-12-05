<p align="center">
  <img src="app-icon.png" alt="GitStudio" width="112" />
</p>

<h1 align="center">GitStudio</h1>

<p align="center">
  <b>A fast, visual Git client for Windows, macOS and Linux.</b><br />
  See your history as a graph, stage line by line, resolve conflicts, review pull requests and
  manage many repositories — without giving up the real <code>git</code> underneath.
</p>

<p align="center">
  <a href="https://github.com/rickymta/git-studio/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rickymta/git-studio?label=release" /></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-informational" />
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-green" /></a>
  <img alt="Languages" src="https://img.shields.io/badge/UI-English%20%7C%20Ti%E1%BA%BFng%20Vi%E1%BB%87t-blueviolet" />
</p>

<p align="center">
  <img src="docs/images/overview.png" alt="GitStudio: commit graph, branches and working tree" />
</p>

## Why GitStudio

- **Real git, nothing hidden.** GitStudio's Rust core drives the `git` CLI, so your hooks,
  credential helpers, Git LFS, signing and `.gitconfig` behave exactly as they do in a terminal.
- **Everything visible at once.** Branches, remotes, tags, stashes, pull requests and your
  uncommitted work sit on one commit graph, with the diff one click away.
- **Built for many repositories.** Tabs, workspaces, folder groups, a Launchpad across all your
  repositories and a Spotlight search that jumps anywhere.
- **Safe to experiment.** Undo / Redo for git operations, a reflog view to recover lost commits and
  a merge preview before anything is written.
- **Light and native.** Tauri 2 + React 19, small installers, fast on very large histories,
  English and Vietnamese interface, dark and light themes.

## Contents

- [Install](#install)
- [Features](#features)
  - [Repositories, tabs and workspaces](#repositories-tabs-and-workspaces)
  - [Commit graph](#commit-graph)
  - [Commit and branch menus](#commit-and-branch-menus)
  - [Working tree and commits](#working-tree-and-commits)
  - [Diff viewer](#diff-viewer)
  - [Merge, rebase and conflicts](#merge-rebase-and-conflicts)
  - [Branches, remotes, pull and push](#branches-remotes-pull-and-push)
  - [History tools](#history-tools)
  - [GitHub, GitLab and Launchpad](#github-gitlab-and-launchpad)
  - [More git power](#more-git-power)
  - [Spotlight, terminal and activity](#spotlight-terminal-and-activity)
  - [File manager integration](#file-manager-integration)
  - [Preferences and customization](#preferences-and-customization)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [GitHub sign-in](#github-sign-in)
- [Development](#development)
- [Releases](#releases-github-actions)
- [Project layout](#project-layout)
- [License](#license)

## Install

Download the installer for your platform from the
[Releases](https://github.com/rickymta/git-studio/releases) page:

| Platform | Files                                                                            |
| -------- | -------------------------------------------------------------------------------- |
| Windows  | `GitStudio_x.y.z_windows-x64-setup.exe` or `…_windows-x64.msi`                   |
| macOS    | `GitStudio_x.y.z_macos-aarch64.dmg` (Apple Silicon) or `…_macos-x64.dmg` (Intel) |
| Linux    | `GitStudio_x.y.z_linux-x64.deb`, `.rpm` or `.AppImage`                           |

Git must be installed and on `PATH`. Builds are not code-signed yet: Windows SmartScreen and macOS
Gatekeeper may ask you to confirm the first launch (on macOS: right-click the app → Open, or
`xattr -dr com.apple.quarantine /Applications/GitStudio.app`). `SHA256SUMS.txt` in each release lets
you verify the downloads. Only one GitStudio window runs at a time: launching it again focuses the
open one.

## Features

### Repositories, tabs and workspaces

- **Open, clone or init** a repository: clone from a URL, or pick one of your GitHub / GitLab
  repositories from a list.
- **Repository tabs** that scale to dozens of open repositories: pin, reorder by dragging, colour
  and tag tabs, reopen closed tabs (Ctrl+Shift+T), switch with Ctrl+Tab, and reopen last session's
  tabs on start-up.
- **Workspaces**: named groups of repositories, organised in folders, with an overview of each
  repository's branch, changes and ahead / behind state. Add or clone repositories straight into
  the active workspace.
- **Changes made outside the app** (terminal, IDE) show up within seconds.

<p align="center"><img src="docs/images/workspace.png" alt="Workspace overview" width="90%" /></p>

### Commit graph

- Coloured lanes, merges, branch / tag / HEAD badges, stashes drawn on the graph and a **WIP row**
  for uncommitted work.
- **Smart branch visibility**: Solo, Hide and Pin to Left for any branch; dimmed rows keep lanes
  unbroken.
- Author avatars (Gravatar), commit signatures, resizable and configurable columns.
- Fast on huge repositories: a short first page, more commits loaded as you scroll, keyboard
  navigation (↑ / ↓, J / K) and Go to HEAD (Ctrl+Shift+H).

<p align="center"><img src="docs/images/graph.png" alt="Commit graph with branches, tags and stashes" width="90%" /></p>

### Commit and branch menus

The same right-click menu for the same object everywhere — graph, sidebar and toolbar:

- **Commits**: checkout, create branch / worktree / tag here, reset soft / mixed / hard, revert,
  cherry-pick, edit message, drop, move up / down, compare with the working directory, create /
  apply patches, start bisect, start a pull request, copy SHA or link. Select several commits to
  cherry-pick, squash, drop or move them together, compare two of them or make one patch file.
- **Branches**: checkout, merge (with preview, or squash) / rebase into the current branch,
  fast-forward, push, pull, set upstream, rename, delete (local and remote), open or create a
  worktree, create a pull / merge request, copy name or link.
- **Graph view**: Solo, Hide and Pin to Left from the same menu.

<p align="center"><img src="docs/images/commit-menu.png" alt="Commit right-click menu" width="90%" /></p>

### Working tree and commits

- Stage, unstage and discard **per file, per hunk or per line**, or everything at once.
- Commit with a summary and description, **amend**, edit the message of HEAD in place, stage all +
  commit (Ctrl+Shift+Enter) and push right after committing.
- **Stash** everything or only the staged files, with a title and description; apply, pop, drop or
  turn a stash into a branch.
- Add files or patterns to `.gitignore`, and clean untracked files with a preview.

<p align="center"><img src="docs/images/working-tree.png" alt="Staging changes and writing a commit" width="90%" /></p>

### Diff viewer

- **Hunk, inline and split** views, word wrap, whitespace options, previous / next change.
- Syntax highlighting for the common languages, **image diff** for pictures.
- **Blame** and **file history** for any file.
- **Edit the file in place** — GitStudio keeps its encoding and line endings.
- Open the diff in your own external diff tool if you prefer.

<p align="center"><img src="docs/images/diff.png" alt="Split diff view" width="90%" /></p>

### Merge, rebase and conflicts

- **Merge preview**: see which files a merge will change — and whether it will conflict — before
  anything is written; merges without conflicts happen straight away. Squash merges too.
- **Interactive rebase**: pick, reword, squash, fixup, drop and reorder commits in a dialog.
- **Conflict tool**: a merge / rebase / cherry-pick / revert in progress is always visible; take
  ours or theirs per file, per chunk or per line, see the output as you go, edit it by hand, then
  continue or abort. External merge tools are supported.

<p align="center"><img src="docs/images/conflict.png" alt="Conflict tool: pick lines from both sides and see the output" width="90%" /></p>

<p align="center"><img src="docs/images/rebase.png" alt="Interactive rebase dialog" width="90%" /></p>

### Branches, remotes, pull and push

- Local and remote branches with tracking info and **ahead / behind** counts, HEAD (detached)
  handling, worktrees shown in the sidebar.
- **Fetch** (with prune, on a timer if you like), **pull** (merge / rebase / fast-forward only) and
  **push** per remote; force-with-lease is offered when a push is rejected.
- Add or edit remotes from a URL, or from your GitHub / GitLab repositories; separate pull and push
  URLs.

### History tools

- **Search** the loaded graph (message, author, SHA) or the **whole history** with git (content,
  file path).
- **Compare** any two commits, branches or tags.
- **Reflog** (HEAD history) in the sidebar, with recovery of lost commits.
- **Bisect** from the commit menu, with a progress banner (good / bad / skip).
- **Undo / Redo** of git operations: commit, merge, pull, reset, cherry-pick, revert, drop,
  reword, rename, branch and tag changes.

### GitHub, GitLab and Launchpad

- **Sign in** with a personal access token or in the browser (OAuth device flow), or import the
  token of the `gh` CLI / git credential helper. Tokens are kept in the OS credential store and
  used for HTTPS git.
- Browse and clone your repositories, manage SSH keys, and get warned before a token expires.
- **Pull requests / merge requests** in the sidebar: open, check out, create and merge them.
- **Launchpad** (Ctrl+Shift+K): pull requests, issues and uncommitted work across all your
  repositories in one list.

<p align="center"><img src="docs/images/launchpad.png" alt="Launchpad" width="90%" /></p>

### More git power

- **Submodules**: list, add, update, sync and deinitialise.
- **Git LFS**: tracked patterns, pull / fetch / prune, track files from the file list.
- **Worktrees**: create from any commit or branch, open them in a tab.
- **Commit signing**: shows signature status; configure GPG or SSH signing.
- **Repository maintenance**: gc (normal or aggressive), prune, repack, commit-graph, pack-refs
  and fsck from one dialog, with the repository's size.
- **Credentials and SSH**: several accounts per host, chosen per repository or as the default;
  generate, test and upload SSH keys.

### Spotlight, terminal and activity

- **Spotlight** (Ctrl+F): one search box for commits, branches, tags, files and actions; Ctrl+P
  jumps to any open tab or workspace repository.
- **Built-in terminal** (Ctrl+\`), using your Windows Terminal font on Windows; Alt+T opens your
  default terminal in the repository.
- **Activity Logs** (Ctrl+Shift+L): every git command GitStudio ran, with its output.

<p align="center"><img src="docs/images/spotlight.png" alt="Spotlight search" width="90%" /></p>

### File manager integration

<img src="src-tauri/overlay/overlay-clean.png" alt="clean" width="20" /> clean ·
<img src="src-tauri/overlay/overlay-changed.png" alt="changed" width="20" /> changed ·
<img src="src-tauri/overlay/overlay-danger.png" alt="conflict" width="20" /> needs attention

- **Status badges** on repository folders and the files inside them, in Explorer, Finder and
  Nautilus / Nemo / Caja.
- **"Open with GitStudio"** when you right-click a folder (or the empty space inside one).

Preferences → **File manager icons** turns both on or off (on by default).

<details>
<summary>How it works on each platform</summary>

- GitStudio (or `GitStudio --overlay-serve`, started at sign-in) writes `overlay-status.json` in
  the config folder every 5 seconds; the file-manager extensions only read it, they never run git.
  Covered: recent repositories, workspace members and the other repositories in the same folders.
  - **Windows**: Explorer overlay handler (`crates/gitstudio-overlay-win`), installed after one
    administrator prompt. Explorer shows only 15 overlay handlers in total; GitStudio's sort first.
  - **macOS**: Finder Sync extension (`macos/finder-sync`), in `GitStudio.app/Contents/PlugIns`;
    enable it in System Settings → Login Items & Extensions if needed.
  - **Linux**: extension for Nautilus / Nemo / Caja (`src-tauri/overlay/gitstudio_overlay.py`).
    The python bindings come from your distribution; Preferences offers the command to install
    them.
- "Open with GitStudio" is a per-user registry entry on Windows (on Windows 11, under _Show more
  options_); on macOS and Linux the extensions above add it.

</details>

### Preferences and customization

- **Dark and light themes** with a brightness slider for each, zoom (Ctrl + / − / 0),
  **English or Vietnamese** interface.
- General: auto-fetch interval, auto-prune, default branch name, pull strategy, commits loaded in
  the graph, remember tabs, Gravatar.
- Profile (name / email), SSH, credentials, commit signing, integrations, **external diff / merge
  tools**, repository-specific settings.
- **Import from GitKraken Desktop**: repositories, tabs and SSH key.
- **Data & History**: activity history, settings and UI state live in small files in the config
  folder, with size limits and automatic clean-up (30 days by default).
- A **Help** button in the status bar sends a support request straight from the app.

<p align="center"><img src="docs/images/light-theme.png" alt="Light theme" width="90%" /></p>

## Keyboard shortcuts

Press **Ctrl+/** in the app for the full list (⌘ instead of Ctrl on macOS).

| Action                              | Keys                           |
| ----------------------------------- | ------------------------------ |
| Search commits / Spotlight          | Ctrl+F                         |
| Go to repository                    | Ctrl+P                         |
| Filter branches and repositories    | Ctrl+Alt+F                     |
| Create branch                       | Ctrl+B                         |
| Fetch all                           | Ctrl+L                         |
| Commit / stage all + commit         | Ctrl+Enter / Ctrl+Shift+Enter  |
| Stage / unstage current file        | S / U                          |
| Stage / unstage all files           | Ctrl+Shift+S / Ctrl+Shift+U    |
| Undo / redo                         | Ctrl+Z / Ctrl+Y                |
| Go to HEAD                          | Ctrl+Shift+H                   |
| New tab / close tab / reopen closed | Ctrl+T / Ctrl+W / Ctrl+Shift+T |
| Switch to recent tab                | Ctrl+Tab                       |
| In-app terminal / default terminal  | Ctrl+\` / Alt+T                |
| Launchpad / Activity Logs           | Ctrl+Shift+K / Ctrl+Shift+L    |
| Refresh                             | F5 or Ctrl+R                   |

## GitHub sign-in

- **Personal access token** works out of the box (classic: `repo`, `read:org`, `user:email`,
  `workflow`; or fine-grained with Contents + Pull requests read/write).
- **Sign in with browser** uses the OAuth device flow and needs the client ID of a GitHub OAuth App
  with _Enable Device Flow_ ticked. Put it in Preferences, or set `GITSTUDIO_GITHUB_CLIENT_ID`.

## Development

Requirements: Git, Node 22 + pnpm 9, Rust (stable, edition 2024).

```bash
pnpm install
pnpm tauri dev          # desktop app
```

Browser-only UI against the real backend (handy for UI work):

```bash
pnpm bridge             # HTTP bridge on 127.0.0.1:1421 (debug builds only)
pnpm dev                # http://localhost:1420
```

Checks (the same as CI):

```bash
pnpm lint && pnpm test && pnpm build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace          # integration tests against real temporary repositories
```

`node scripts/build-overlay.mjs` builds the file-manager piece for the current platform (it also
runs before `tauri build`); `python scripts/overlay-icons.py` redraws the status badges.

Local release build: `pnpm tauri build`.

See [CONTRIBUTING.md](CONTRIBUTING.md) for conventions, translations and pull requests.

## Releases (GitHub Actions)

- **Release** (`.github/workflows/release.yml`) runs when a `vX.Y.Z` tag on `main` is pushed: it
  runs CI on the tagged commit, creates a draft GitHub release (notes from `CHANGELOG.md`), builds
  the installers — Windows `.msi` + `-setup.exe`, macOS `.dmg` (Apple Silicon and Intel), Linux
  `.deb` / `.rpm` / `.AppImage` — uploads them with `SHA256SUMS.txt` and publishes. Code signing is
  optional (`WINDOWS_CERTIFICATE*`, `APPLE_*` secrets).
- **CI** (`.github/workflows/ci.yml`) is called by the release (or started by hand from the Actions
  tab): version files in sync, lint / test / build, `cargo fmt`, `cargo clippy -D warnings` and
  `cargo test` on Windows, macOS and Linux, plus the file-manager extension for each platform.

Cutting a release:

```bash
pnpm release patch        # or minor | major | x.y.z: bumps the 3 version files, CHANGELOG, commits, tags
git push origin main
git push origin vX.Y.Z    # starts the Release workflow
```

`pnpm release --check` verifies that `package.json`, `src-tauri/tauri.conf.json` and `Cargo.toml`
carry the same version.

## Project layout

```
crates/gitstudio-core         git, GitHub / GitLab and app data; one `dispatch(cmd, args)` entry point
crates/gitstudio-overlay-win  Explorer icon-overlay DLL (Windows)
macos/finder-sync             Finder Sync extension (macOS)
src-tauri                     Tauri shell (one `call` command), dev HTTP bridge, bundled resources
src                           React UI (features/, stores/, lib/, locales/)
scripts                       release, overlay build and icon scripts
docs/images                   screenshots used in this README
```

## License

[MIT](LICENSE)
