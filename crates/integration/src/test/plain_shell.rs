use warp::{
    integration_testing::{
        terminal::{
            assert_active_block_output_for_single_terminal_in_tab,
            assert_active_block_received_precmd, assert_input_is_focused,
            assert_no_block_executing, execute_command_for_single_terminal_in_tab,
            execute_long_running_command,
            util::{current_shell_starter_and_version, ExpectedExitStatus},
            wait_until_bootstrapped_single_pane_for_tab,
        },
        view_getters::single_terminal_view_for_tab,
    },
    terminal::shell::ShellType,
};
use warpui::{async_assert_eq, integration::TestStep};

use super::{new_builder, Builder};

pub fn test_plain_subshell_returns_to_integrated_shell() -> Builder {
    let (starter, _) = current_shell_starter_and_version();
    let shell = starter.shell_type();
    new_builder()
        .set_should_run_test(move || !matches!(shell, ShellType::PowerShell))
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_long_running_command(0, shell.name().to_owned()))
        .with_step(TestStep::new("Record the outer command block").with_action(
            |app, window_id, data| {
                let terminal = single_terminal_view_for_tab(app, window_id, 0);
                terminal.read(app, |view, _| {
                    data.insert("outer_block", view.model.lock().active_block_id().clone());
                });
            },
        ))
        .with_step(
            TestStep::new("Execute commands using the subshell's own line editor")
                .with_typed_characters(&["printf 'plain-%s\\n' 'shell-ready'"])
                .with_keystrokes(&["enter"])
                .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                    regex::Regex::new(r"(?m)^plain-shell-ready\r?$").unwrap(),
                    0,
                )),
        )
        .with_step(
            TestStep::new("Inner commands stay in the outer command block")
                .add_named_assertion_with_data_from_prior_step(
                    "the subshell has no integrated blocks",
                    |app, window_id, data| {
                        let outer_block: &warp::terminal::model::BlockId =
                            data.get("outer_block").unwrap();
                        single_terminal_view_for_tab(app, window_id, 0).read(app, |view, _| {
                            async_assert_eq!(view.model.lock().active_block_id(), outer_block)
                        })
                    },
                ),
        )
        .with_step(
            TestStep::new("Exit the subshell")
                .with_typed_characters(&["exit"])
                .with_keystrokes(&["enter"])
                .add_assertion(assert_no_block_executing(0, 0))
                .add_assertion(assert_active_block_received_precmd(0, 0))
                .add_assertion(assert_input_is_focused()),
        )
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo integrated-shell-ready".to_owned(),
            ExpectedExitStatus::Success,
            "integrated-shell-ready",
        ))
}

#[cfg(unix)]
pub fn test_ssh_runs_without_integration_wrapper() -> Builder {
    use std::os::unix::fs::PermissionsExt;

    let (starter, _) = current_shell_starter_and_version();
    let shell = starter.shell_type();
    let set_path = if matches!(shell, ShellType::Fish) {
        "set -gx PATH \"$HOME/.warper-test-bin\" $PATH"
    } else {
        "export PATH=\"$HOME/.warper-test-bin:$PATH\""
    };
    new_builder()
        .set_should_run_test(move || !matches!(shell, ShellType::PowerShell))
        .with_setup(|utils| {
            let bin = utils.test_dir().join(".warper-test-bin");
            std::fs::create_dir_all(&bin).unwrap();
            let ssh = bin.join("ssh");
            std::fs::write(&ssh, "#!/bin/sh\nprintf 'plain-ssh:%s\\n' \"$@\"\n").unwrap();
            std::fs::set_permissions(ssh, std::fs::Permissions::from_mode(0o755)).unwrap();
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            set_path.to_owned(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "type ssh".to_owned(),
            ExpectedExitStatus::Success,
            regex::Regex::new(r"\.warper-test-bin/ssh").unwrap(),
        ))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "ssh -p 2222 fake-host".to_owned(),
            ExpectedExitStatus::Success,
            regex::Regex::new(r"plain-ssh:-p\s+plain-ssh:2222\s+plain-ssh:fake-host").unwrap(),
        ))
}

pub fn test_removed_integration_settings_are_ignored() -> Builder {
    use warp::{features::FeatureFlag, settings::FontSettings};
    use warpui::SingletonEntity;

    FeatureFlag::SettingsFile.set_enabled(true);
    new_builder()
        .with_setup(|_| {
            let path = warp::settings::user_preferences_toml_file_path();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(
                path,
                r#"
[appearance.text]
font_size = 19.0
[warpify.ssh]
enable_legacy_ssh_wrapper = true
ssh_hosts_denylist = []
[warpify.subshells]
added_subshell_commands = [".*"]
subshell_commands_denylist = []
"#,
            )
            .unwrap();
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            TestStep::new("Retained settings load beside obsolete Warpify values")
                .add_named_assertion("font size is preserved", |app, _| {
                    app.read(|ctx| {
                        async_assert_eq!(*FontSettings::as_ref(ctx).monospace_font_size, 19.0)
                    })
                }),
        )
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo settings-loaded".to_owned(),
            ExpectedExitStatus::Success,
            "settings-loaded",
        ))
}
