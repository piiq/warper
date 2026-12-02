# WARPER-019: remove subshell and remote shell integration

## Summary

Remove Warpify for shells entered by running a command, including local subshells, SSH sessions, and container shells. Keep normal shell integration for the shell Warper starts when opening a window, tab, or pane. Remove the Warpify settings page without adding a replacement.

## Behavior

### Regular terminal startup

1. Opening a window, tab, or pane continues to start the configured shell with Warper's existing integration. Command input, command blocks, exit statuses, current-directory tracking, history, completions, prompt preferences, and supported third-party CLI-agent integration retain their behavior in that shell.
2. Existing startup-shell choices, new-session shell choices, and tab-config shell settings remain available. Choosing another supported local shell when creating a terminal remains supported. No new integration toggle or setup prompt is introduced.
3. Startup commands and tab-config commands receive the same treatment as commands typed into a terminal. Starting an SSH session, container shell, or subshell through those commands does not enable integration in the entered shell.

### Shells entered through commands

4. Running `zsh`, `bash`, or `fish` inside an existing terminal opens an ordinary subshell. Warper does not offer or activate integration in it. This also applies to shells entered through tools such as `poetry shell`, `pipenv shell`, and other environment wrappers.
5. Running `ssh`, an SSH alias, or another remote-shell command uses that command's normal behavior. Warper does not install an SSH wrapper, append remote bootstrap commands, add integration-specific SSH options, start a remote tmux session, or inject shell integration into the remote session. User-defined aliases, functions, SSH options, and SSH configuration remain effective.
6. Entering a container through commands such as `docker run` or `docker exec` provides an ordinary terminal session. Warper does not detect the command in order to offer integration, send bootstrap scripts into the container, or install anything there.
7. No “Warpify subshell” or “Warpify SSH session” chip, banner, shortcut hint, success block, error block, retry control, or installation prompt appears. The removal applies to both automatic and manually invoked integration paths.
8. Warper does not download, install, update, or launch remote software for shell integration. Remove the remote tmux installation choices, including package-manager installation and installation into `~/.warp/tmux`. Warper does not create remote startup files or alter remote shell configuration for integration.
9. While one of these commands is running, input goes to the terminal program using its normal prompt and line editing. Warper does not provide an integrated command editor, per-command blocks, remote-directory tracking, or remote command history inside it. Output remains visible and searchable within the outer command's terminal output.
10. Exiting the entered shell or disconnecting from SSH returns control to the original shell. Warper's command input and normal integration resume there without reopening the tab. Typing, pasting, control keys, resizing, scrollback, and alternate-screen applications continue to work during and after the command.

### Removed controls and dependent features

11. Remove the Warpify settings page, its “Added commands” and “Denylisted commands” lists, SSH host exclusions, and the “Warper SSH Wrapper” setting. Remove their settings-search results and configuration-schema entries. There is no replacement “Local shell integration” page.
12. Delete every entry point dedicated to subshell or remote integration, including its registration and handler. This includes the Docker `/docker/open_subshell` URI route, the `terminal:warpify_subshell` and `terminal:warpify_ssh_session` actions, and the `root_view:open_new_tab_insert_subshell_command_and_bootstrap_if_supported` action. Remove related shortcuts, palette entries, menus, accessibility actions, and help links. No old integration route, alias, compatibility endpoint, or feature-specific rejection handler remains. Requests using deleted names fall through to the application's generic unknown-action or unsupported-URI handling. Ordinary routes for retained features, such as opening a tab or window, remain available without subshell or remote bootstrapping.
13. Remove Warper's built-in SSH file-upload flow that depends on integrated SSH session information, including drag-and-drop uploads, progress UI, password prompts, and cancel controls. Ordinary terminal file drops retain their path-insertion behavior and do not start an upload. Users can continue to run `scp`, `sftp`, `rsync`, and other transfer tools themselves.
14. External file opening remains supported, including terminal-based editors selected through `$EDITOR`. Removing shared subshell-launch machinery must preserve the existing ability to open a terminal tab and prepare the editor command, without enabling nested-shell integration.
15. Third-party CLI agents remain ordinary executable programs. Their existing integration in the regular Warper-launched shell stays supported. This change does not add agent integration inside plain subshells, remote sessions, or containers, and does not restrict commands or connections those programs initiate.

### Existing data and terminal state

16. Previously saved Warpify preferences cannot reactivate the removed behavior. Existing settings files remain loadable without requiring manual edits or resetting unrelated preferences. A one-time database migration removes obsolete SSH and subshell chip entries from saved terminal prompt snapshots, preserving supported chips, their order, and prompt layout. The snapshot reader remains strict; removed chip types are not retained for compatibility.
17. Do not connect to servers or containers to clean up previous installations. Existing remote tmux installations, files, user shell configuration, SSH configuration, and container contents are left untouched. Remove the obsolete snapshot chip entries described above and preserve all other user data locally and remotely.
18. Tabs, split panes, tab configs, session restoration, themes, keybindings for retained actions, local terminal history, and their storage paths remain intact. Moving a tab to a new window preserves a running SSH, container, or subshell process as it does any other terminal program. Running-command close warnings remain effective.

## Scope

Remove the implementations, bundled scripts, settings, feature flags, background tasks, and dependencies dedicated to subshell and remote shell integration, including dormant legacy paths. Hiding controls or disabling feature flags does not satisfy the removal. Keep shared terminal rendering, process handling, and shell startup support required by regular terminals.

This change removes Warper's integration with entered shells, not the ability to run shells, SSH, containers, tmux, or file-transfer tools. Commands and scripts explicitly run by the user retain their normal effects. Ordinary inherited environment variables are not subject to a new filtering policy.

Reconcile directly affected documentation, examples, tests, and development instructions during implementation. Keep earlier numbered specs unchanged; this spec supersedes their requirements to retain integrated SSH behavior and built-in SSH uploads.

## Validation

- Open fresh windows, tabs, split panes, and tab configs with the supported startup shells. Execute commands and confirm input editing, separate blocks, exit statuses, current-directory tracking, history, completions, and prompt preferences.
- Type `zsh`, `bash`, and `fish` as commands. Confirm ordinary shell prompts, working input and output, and no Warpify chip or banner. Exit each shell and execute another command through Warper's input editor.
- Enter a shell through an environment wrapper and through a container command. Confirm that no integration prompt, bootstrap, installation, or integrated inner-command blocks appear. Repeat with a tab-config startup command.
- Connect through `ssh` and an SSH alias, with and without remote tmux installed. Confirm ordinary authentication and terminal behavior, no added integration commands or SSH options, and no installation prompts. Confirm that the user's configured remote command still runs.
- Run an alternate-screen application in an entered shell, resize the window, paste text, and send control keys. Move its tab to a new window, then exit back to the original shell and confirm that normal Warper input works.
- Inspect settings, settings search, shortcut settings, palettes, and action and URI registrations. Confirm that Warpify controls and dedicated route registrations and handlers are deleted. Requests using deleted names receive the generic unsupported-request result without entering a feature-specific handler. Confirm that ordinary tab and window routes remain usable. Restart with obsolete Warpify preferences and confirm that normal settings load and removed behavior stays absent.
- Drop a file into a terminal and confirm normal path insertion without an SSH upload flow. Run a user-selected transfer command and confirm that it remains usable.
- Open a file through a configured external editor and through `$EDITOR` pointing to a terminal editor. Run a supported third-party CLI agent in a regular terminal and confirm its existing input, status, and notification behavior.
- Quit and restart with session restoration enabled. Confirm retained terminal layouts, directories, settings, and history, with no remote cleanup or installation activity.
