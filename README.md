<!-- rumdl-disable MD033 MD041 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="public/warper_banner_dark.jpg">
    <source media="(prefers-color-scheme: light)" srcset="public/warper_banner_light.jpg">
    <img src="public/warper_banner_light.jpg" alt="Warper" width="90%" />
  </picture>
</p>

> **warper** /ˈwɔːpə(r)/ *adj.* — comparative form of *warp*; more warp than the thing being compared to.
> 
> **example:** *"I just wanted a terminal. But warper."*
> 
> **antonym:** *a terminal that asks for your email before it lets you `cd`.*

<p align="center">
  <img src="public/warper_screenshot.png" alt="Warper terminal" width="100%" />
</p>

<p align="center"><sub>Warper is a hard fork of <a href="https://www.warp.dev">Warp</a>.</sub></p>

---

## Why this exists

Warper keeps Warp's terminal and third-party CLI-agent integration. Built-in AI and Warp-hosted services have been removed.

[piiq](https://github.com/piiq) maintains Warper as an everyday terminal. [This repository](https://github.com/piiq/warper) is the home for development, documentation, and support.

---

## What's in

### Terminal

Native Rust app with blocks, panes, tabs, session restoration, command history, shell integration, command palette, themes, keybindings, tab configs, Git worktree helpers, external file opening, and a background image picker.

Zsh completions come from the running shell, including completion functions configured in your `.zshrc`. Warper displays the results in its completion popup and preserves zsh's inserted text and cursor position. There is no bundled command-completion catalog. Other shells retain generic command and path suggestions.

Tab inserts zsh's unambiguous completion, including a shared directory prefix. After a prefix expansion, the next Tab lists ambiguous matches without preselecting one. Subsequent Tabs preview matches while keeping the menu open; Enter accepts a selected match without executing the command. Completing a directory preserves its slash so the next completion can descend into it. Large lists show a confirmation question using zsh's match count, line count, and `LISTMAX` policy. Answer `y`, Space, or Tab to show the list; `n`, Enter, or Escape dismisses it without changing the command.

Native completion popups fit their contents. Lists of up to eight matches stay in one column; larger lists can use multiple monospaced columns within the pane. Vertical option lists include the shell's labels and help text. Lists scroll vertically and follow selection made with Tab, Shift-Tab, or the arrow keys.

Shell integration applies to the shell started for each terminal. Nested shells, SSH sessions, and container shells use ordinary terminal input, with no Warpify prompts, injected integration scripts, or remote installation flows.

Right-click a tab and choose “Move Tab to New Window” to move it with all its panes and running sessions. The source window must contain at least two tabs.

### Third-party CLI agents

Run `codex`, `claude`, `gemini`, or another supported CLI agent in the terminal. Warper adds a status indicator, optional rich input, and a finish notification.

---

## What's out

If a feature needs an account, a server, a billing entitlement, a team object, a shared session, or any Warp.dev infrastructure, it's out of scope. Specifically removed:

- Built-in AI, Agent Mode, model providers, API-key management, MCP servers, skills discovery, AI indexing, and agent orchestration
- Built-in diff review, its viewer/editor, review comments, and toolbar indicator. Passive Git statistics remain in terminal input.
- Built-in file editor, file explorer, notebooks, Markdown file previews, repository file search, and language-server management
- Saved-command workflows, workflow aliases, named environment-variable collections, and multiwindow launch configs. Terminal tab configs remain supported.
- Subshell and remote Warpify integration, its settings and prompts, remote tmux installation, and built-in SSH uploads. Command-line SSH, containers, tmux, and file-transfer tools remain usable.
- Accounts, sign-up, sign-in, SSO, anonymous cloud users, subscriptions
- Billing, plans, credits, usage limits, upgrade prompts
- Warp Drive, team drives, shared-with-me, cloud trash
- Teams, enterprise admin, ACLs, roles, audit, hosted workspaces
- Session sharing, remote control, RTC presence, link collaboration
- Oz, cloud agents, and hosted task orchestration
- Telemetry upload, hosted crash reporting, RudderStack, Sentry, Warp-hosted autoupdate

---

## Local data

Warper settings and terminal state live on disk. Third-party CLI agents manage their own credentials and data. On macOS:

| Thing | Location |
|---|---|
| User settings | `~/.warp-oss/settings.toml` |
| Runtime state, cache, DB | `~/Library/Application Support/dev.warper.Warper/` |
| Logs | `~/Library/Logs/warper.log` |

---

## Building locally

```bash
./script/bootstrap
./script/run
```

Useful checks:

```bash
./script/presubmit
./script/warper_offline_local_smoke
./script/check_warper_static_denylist all-runtime
```

On macOS, `./script/run` produces `target/debug/bundle/osx/Warper.app`. Development instructions live in [AGENTS.md](AGENTS.md).

To test native completions and cursor blinking with your Zsh configuration and Oh My Zsh plugins in the rendered UI:

```bash
WARP_INTEGRATION_TEST_ZSHRC="$HOME/.zshrc" \
WARPUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS=1 \
WARP_INTEGRATION_TEST_VIDEO=test_native_zsh_completions_user_configuration \
cargo run -p integration --bin integration -- test_native_zsh_completions_user_configuration
```

The test sources the selected `.zshrc`, checks Git and the Oh My Zsh `gco` alias, and selects a completion. It uses an isolated home for app state, history, and completion caches. Screenshots and `recording.mp4` are written under `$TMPDIR/warp_integration_test_artifacts/test_native_zsh_completions_user_configuration/`.

Run `test_native_zsh_tab_interactions_user_configuration` with the same environment variables to compare folder, subfolder, and `ls -` Tab sequences in Warper's input and a plain `zsh` launched inside Warper. This test checks the text and selection after each Tab, rapid Tab presses, and continuing into a completed directory. Its screenshots are saved under the corresponding test name in the artifacts directory.

`test_native_zsh_large_list_user_configuration` creates 200 subdirectories and tests `ls <Tab>`, declining and accepting the confirmation question, column navigation, and scrolling to the last match. It also captures the native prompt and column listing in a plain Zsh for comparison.

`test_native_zsh_pending_completions_user_configuration` holds a real completion function until the UI dismisses a refresh or sends queued keys. It checks that a delayed response cannot reopen the menu and that rapid or interleaved Tab/Enter presses execute the selected command. `test_native_zsh_pending_completions` runs the same cases with an isolated Zsh configuration in CI.

---

## CI

CI and CodeQL validate pull requests targeting `master`. Merging a pull request does not trigger a second validation run. Direct pushes to `master` do not trigger validation.

Run the Warper CI workflow manually for full OS tests. CodeQL also scans `master` weekly and supports manual runs. Dependency caches from a pull request are reusable by later updates to that same pull request.

---

## Releases

Pushing a `warper-vX.Y.Z` tag runs the macOS release workflow. The tag must match the version in `app/Cargo.toml`, with `Cargo.lock` updated in the same commit.

The workflow builds an optimized Apple Silicon (arm64) app and attaches its DMG to a draft [GitHub Release](https://github.com/piiq/warper/releases). Review the draft's notes and publish it on GitHub. The app uses ad-hoc signing and is not Apple-notarized. Apple credentials are not required. Windows, Linux, and Intel Mac release packages are not built.

The workflow can also be rerun manually with an existing release tag. Reruns update draft assets. Published release assets require a new version.

---

## Upstream, license, and credits

This project is independent from Warp.dev. The names "Warp" and "Warp.dev", the related marks, and the hosted services belong to their respective owners. Warper exists because the Warp team released enough of their code to make a fork like this possible. Please don't report Warper-specific bugs against upstream Warp unless they also reproduce there.

The upstream licensing structure is preserved:

- `warpui_core` and `warpui` are MIT-licensed. See [LICENSE-MIT](LICENSE-MIT).
- Everything else in this repository is AGPL v3. See [LICENSE-AGPL](LICENSE-AGPL).

Downstream users and contributors should preserve upstream notices and comply with the applicable licenses.

Open-source dependencies inherited from Warp include:

- [Tokio](https://github.com/tokio-rs/tokio)
- [NuShell](https://github.com/nushell/nushell)
- [Warp Server Framework](https://github.com/seanmonstar/warp)
- [Alacritty](https://github.com/alacritty/alacritty)
- [Hyper](https://github.com/hyperium/hyper)
- [FontKit](https://github.com/servo/font-kit)
- [Core Foundation Rust bindings](https://github.com/servo/core-foundation-rs)
- [Smol](https://github.com/smol-rs/smol)

Thanks to all of them.

---
