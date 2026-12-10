# Warper development

## Product scope

- Keep terminal sessions, shell integration, blocks, command history, tabs, panes, session restoration, themes, keybindings, tab configs, and third-party CLI-agent integration working.
- Zsh command completion uses the running shell's completion system and user-installed completion functions, displayed in the terminal completion popup. The bundled command-signature catalog, its generators, and the experimental JavaScript completion engine are removed. Other shells retain generic command and path suggestions.
- Shell integration applies to shells Warper starts for windows, tabs, and panes. Subshell, SSH, and container Warpify integration, remote installation flows, and built-in SSH uploads are removed under [WARPER-019](specs/WARPER-019/PRODUCT.md). Commands entering those environments run as ordinary terminal programs.
- Built-in file editing, the file explorer, notebooks, repository file search, workflows, environment collections, and launch configs are removed under [WARPER-017](specs/WARPER-017/PRODUCT.md). Preserve tab configs, their worktree helpers, and external file opening.
- Built-in AI, model providers, MCP management, agent orchestration, and the diff review viewer/editor are removed. Git diff statistics remain passive terminal metadata.
- Accounts, billing, hosted Warp Drive, teams, session sharing, Oz, telemetry uploads, hosted crash reporting, Warp autoupdate, and remote feature-flag fetching are removed.
- User requests set development priorities and the scope of upstream ports.
- Preserve the everyday terminal's settings, history, session state, and existing storage paths. Keep test artifacts separate from user data.

## Repository map

- `app/src/terminal/`: terminal views, sessions, shell integration, and third-party CLI-agent support.
- `app/src/workspace/` and `app/src/pane_group/`: windows, tabs, panes, and layout.
- `app/src/settings/` and `app/src/settings_view/`: local settings and their UI.
- `app/src/tab_configs/`: terminal tab templates, parameter pickers, and Git worktree creation.
- `app/src/git_status/`: repository statistics used by terminal chips and branch selection.
- `crates/warpui/`, `crates/warpui_core/`, and `crates/warpui_extras/`: UI framework and rendering.
- `app/src/editor/`: terminal input buffers and editing.
- `crates/persistence/`: SQLite schema and migrations.
- `crates/integration/`: integration tests using the Builder/TestStep framework.
- `specs/`: current requirements and archived design history. Follow the current index in [specs/README.md](specs/README.md).

## Implementation conventions

- Inspect the worktree before editing; other work may be present. Keep changes focused on the request.
- Use existing dependencies and components. Read `.agents/skills/warp-ui-guidelines/SKILL.md` before UI changes.
- Name UI context parameters `ctx` and put them last, before a trailing closure. Remove unused parameters and update callers.
- Prefer imports over long path qualifiers, inferred types where clear, inline format arguments, and exhaustive enum matches.
- Create `MouseStateHandle` values during construction and reuse them across renders. Creating fresh handles during rendering breaks mouse interactions.
- Keep `TerminalModel` lock scopes short. Check callers before acquiring a lock; nested locks on the same model can freeze the terminal. Pass an existing locked reference when appropriate.
- Keep Rust unit tests in separate `*_tests.rs` files or `mod_test.rs`, included through a test module at the end of the implementation file.
- Feature flags live in `crates/warp_features/src/lib.rs`; compile-time feature declarations live in `app/Cargo.toml`, with registration in `app/src/lib.rs`. Add gates when they serve the requested change.
- Update directly affected docs and examples with implementation changes.

## Build and validation

Use the pinned toolchain in `rust-toolchain.toml`.

- `./script/bootstrap`: platform setup.
- `./script/run`: build and run; creates an app bundle on macOS.
- `cargo check -p warp --features gui --all-targets`: compile the app and test targets.
- `cargo fmt --all -- --check`: Rust formatting.
- `cargo nextest run -p warp -E 'test(<name>)'`: focused app tests.
- `./script/presubmit`: optional full local formatting, lint, and test suite.
- `./script/warper_offline_local_smoke`: local-first smoke checks.
- `./script/check_warper_static_denylist all-runtime`: checks the removed hosted-product surfaces.
- `rumdl check <file>`: changed Markdown files.

Run checks that exercise the changed behavior, including compilation, relevant tests, and applicable formatting and lint checks. Use CI for platform-specific validation. Report the checks run and their results.

For shell input and completion changes, run UI tests on a real display with the selected Zsh configuration using `WARP_INTEGRATION_TEST_ZSHRC`. Run `test_native_zsh_completions_user_configuration` and `test_native_zsh_tab_interactions_user_configuration` with Oh My Zsh enabled and isolated history, caches, and app state. Compare folder, subfolder, flag, and repeated-Tab behavior with plain Zsh inside Warper. Verify buffer text, selection, acceptance without execution, text alignment, and a closed popup before Tab when automatic opening is disabled. Inspect the screenshots.

Run `test_native_zsh_pending_completions_user_configuration` to verify Escape against delayed responses and ordered rapid Tab/Enter presses. Keep the corresponding hermetic tests in CI.

For large completion lists, run `test_native_zsh_large_list_user_configuration`. Check the actual confirmation question, both y/n responses, the unchanged command after declining, multiple columns, arrow navigation, and scrolling the final candidate into view. Capture the native Zsh prompt and listing as a visual reference. Check that two-match menus fit their contents in one column and that `ls -` lists option descriptions vertically after confirmation; compare the description text with plain Zsh.

## Release environments

Keep development and production environments separate. Publish CI-built and verified release artifacts from a clean tagged checkout after validation CI passes. Never substitute local builds or bypass blocked CI.

## Specs and collaboration

- Create specs or design documents when the user requests or approves them.
- Number new specs in chronological order. Later specs take precedence where requirements conflict; keep earlier specs unchanged when adding new requirements.
- Keep product requirements current as implementation changes. Use `specs/README.md` to identify current requirements.
- Use neutral branch names such as `fix/...` and `feat/...`.
- Write the PR title as the squash commit subject and the description as its body. Describe the problem, resulting behavior, and relevant validation. Use that title and description when squash-merging.
