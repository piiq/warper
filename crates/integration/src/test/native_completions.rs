use std::collections::HashMap;

use warp::{
    integration_testing::{
        input::{input_contains_string, tab_completions_menu_is_open},
        step::new_step_with_default_assertions,
        terminal::{
            execute_command_for_single_terminal_in_tab,
            util::{current_shell_starter_and_version, ExpectedExitStatus},
            wait_until_bootstrapped_single_pane_for_tab,
        },
    },
    terminal::shell::ShellType,
};

use crate::{
    util::{write_rc_files_for_test, ShellRcType},
    Builder,
};

#[cfg(unix)]
fn user_zsh_builder() -> Builder {
    use command::blocking::Command;
    use std::{os::unix::fs::symlink, path::PathBuf, time::Duration};

    let zshrc = PathBuf::from(
        std::env::var("WARP_INTEGRATION_TEST_ZSHRC")
            .expect("Set WARP_INTEGRATION_TEST_ZSHRC to the actual zshrc to test"),
    );
    assert!(zshrc.is_file(), "The selected zshrc must exist");
    let user_home = zshrc.parent().unwrap().to_owned();

    Builder::new()
        .with_real_display()
        .use_tmp_filesystem_for_test_root_directory()
        .with_timeout(Duration::from_secs(180))
        .with_setup(move |utils| {
            let home = utils.test_dir();
            assert!(Command::new("git")
                .args(["init", "--quiet"])
                .arg(&home)
                .status()
                .unwrap()
                .success());
            for name in [
                ".oh-my-zsh",
                ".zfunc",
                ".zsh",
                ".opencode",
                ".cargo",
                ".bun",
                ".zprofile",
            ] {
                let source = user_home.join(name);
                if source.exists() && !home.join(name).exists() {
                    symlink(source, home.join(name)).unwrap();
                }
            }
            std::fs::create_dir_all(home.join(".local")).unwrap();
            if user_home.join(".local/bin").is_dir() {
                symlink(user_home.join(".local/bin"), home.join(".local/bin")).unwrap();
            }
            std::fs::create_dir_all(home.join(".cache/oh-my-zsh")).unwrap();
            std::fs::write(home.join(".zsh_history"), "").unwrap();
            std::fs::write(
                home.join(".warper-ui-observer.zsh"),
                r#"
_warper_ui_observe() { print -r -- "$BUFFER" > "$HOME/.zsh-ui-buffer"; }
autoload -Uz add-zle-hook-widget
add-zle-hook-widget line-pre-redraw _warper_ui_observe
PS1='zsh-test> '
RPROMPT=''
print plain-zsh-ready
"#,
            )
            .unwrap();
            write_rc_files_for_test(
                &home,
                r#"
zstyle ':omz:update' mode disabled
export DISABLE_AUTO_UPDATE=true
export ZSH_CACHE_DIR="$HOME/.cache/oh-my-zsh"
export ZSH_COMPDUMP="$HOME/.zcompdump"
HISTFILE="$HOME/.zsh_history"
source "$WARP_INTEGRATION_TEST_ZSHRC"
HISTFILE="$HOME/.zsh_history"
"#,
                [ShellRcType::Zsh],
            );
            let keybindings = user_home.join(".warp-oss/keybindings.yaml");
            if keybindings.is_file() {
                std::fs::create_dir_all(home.join(".warp-integration")).unwrap();
                std::fs::copy(keybindings, home.join(".warp-integration/keybindings.yaml"))
                    .unwrap();
            }
            let settings = user_home.join(".warp-oss/settings.toml");
            if settings.is_file() {
                std::fs::create_dir_all(home.join(".warp-integration")).unwrap();
                std::fs::copy(settings, home.join(".warp-integration/settings.toml")).unwrap();
            }
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            warpui::integration::TestStep::new("Activate the actual test window").with_action(
                |app, window_id, _| {
                    app.update(|ctx| {
                        ctx.windows().show_window_and_focus_app(window_id);
                    })
                },
            ),
        )
}

/// Local visual coverage for the shell configuration explicitly selected by the
/// maintainer. Normal integration tests continue to use hermetic shell fixtures.
#[cfg(unix)]
pub fn test_native_zsh_completions_user_configuration() -> Builder {
    use instant::Instant;
    use std::time::Duration;
    use warpui::integration::TestStep;

    let mut observation_started = None;
    let mut saw_visible_cursor = false;
    let mut saw_hidden_cursor = false;
    user_zsh_builder()
        .with_step(TestStep::new("Observe the actual cursor blinking at the prompt")
            .set_timeout(Duration::from_secs(5))
            .with_take_screenshot("prompt.png")
            .add_named_assertion("the focused cursor becomes visible and hidden", move |app, window_id| {
                use warp::integration_testing::view_getters::single_input_view_for_tab;
                let started = observation_started.get_or_insert_with(Instant::now);
                let visible = single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                    view.editor().read(ctx, |editor, ctx| {
                        editor.all_drawable_selections_data(13., 16., ctx).0.should_draw_cursors
                    })
                });
                saw_visible_cursor |= visible;
                saw_hidden_cursor |= !visible;
                warpui::async_assert!(started.elapsed() >= Duration::from_secs(2)
                    && saw_visible_cursor && saw_hidden_cursor)
            }))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "[[ -n $ZSH && ${plugins[(I)git]} -gt 0 && ${aliases[gco]} == 'git checkout' ]] && print oh-my-zsh-loaded".into(),
            ExpectedExitStatus::Success,
            "oh-my-zsh-loaded",
        ))
        .with_step(new_step_with_default_assertions("Type a real git command")
            .with_typed_characters(&["git checkout --"])
            .add_assertion(native_menu_stays_closed())
            .with_take_screenshot("typed_git.png"))
        .with_step(new_step_with_default_assertions("Press Tab with the actual Oh My Zsh completion settings")
            .with_keystrokes(&["tab"])
            .add_assertion(tab_completions_menu_is_open(0, true))
            .add_assertion(native_completions_contain(&[
                "git checkout --merge", "git checkout --detach", "git checkout --ours", "git checkout --theirs",
            ]))
            .with_take_screenshot("git_completions.png"))
        .with_step(new_step_with_default_assertions("Complete an Oh My Zsh alias")
            .with_keystrokes(&["escape", "ctrl-u"])
            .with_typed_characters(&["gco --"])
            .with_keystrokes(&["tab"])
            .add_assertion(tab_completions_menu_is_open(0, true))
            .add_assertion(native_completions_contain(&[
                "gco --merge", "gco --detach", "gco --ours", "gco --theirs",
            ]))
            .with_take_screenshot("alias_completions.png"))
        .with_step(new_step_with_default_assertions("Narrow the actual alias completions")
            .with_keystrokes(&["escape", "ctrl-u"])
            .with_typed_characters(&["gco --conf"])
            .add_assertion(native_menu_stays_closed()))
        .with_step(new_step_with_default_assertions("Complete the unique shell match with Tab")
            .with_keystrokes(&["tab"])
            .add_assertion(input_contains_string(0, "gco --conflict=".into()))
            .with_take_screenshot("accepted_completion.png"))
        .with_step(new_step_with_default_assertions("Clear the completed command")
            .with_keystrokes(&["ctrl-u"]))
}

fn zsh_builder() -> Builder {
    let (starter, _) = current_shell_starter_and_version();
    Builder::new()
        .set_should_run_test(move || starter.shell_type() == ShellType::Zsh)
        .with_user_defaults(HashMap::from([(
            "CompletionsOpenWhileTyping".into(),
            "false".into(),
        )]))
}

pub fn test_native_zsh_completions_use_user_compdefs() -> Builder {
    zsh_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "_warper_test_git() { compadd -- --from-user-zsh; }; compdef _warper_test_git git; _warper_test_args() { _arguments '--output=[output]:value:(alpha beta)'; }; compdef _warper_test_args warper_test; _warper_test_display() { local -a rows=('alpha:First help' 'beta:Second help'); _describe values rows; }; compdef _warper_test_display warper_display"
                .into(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Complete a user-defined git flag")
                .with_typed_characters(&["git --from-user"])
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(0, "git --from-user-zsh ".into())),
        )
        .with_step(
            new_step_with_default_assertions("Complete an option value after equals")
                .with_keystrokes(&["ctrl-u"])
                .with_typed_characters(&["warper_test --output=a"])
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(0, "warper_test --output=alpha ".into())),
        )
        .with_step(
            new_step_with_default_assertions("Show shell-provided descriptions beside two matches")
                .with_keystrokes(&["ctrl-u"])
                .with_typed_characters(&["warper_display "])
                .with_keystrokes(&["tab"])
                .add_assertion(native_completions_contain(&["warper_display alpha", "warper_display beta"]))
                .add_named_assertion("the displayed rows include the shell's help text", |app, window_id| {
                    use warp::integration_testing::view_getters::single_input_view_for_tab;
                    use warp::terminal::input::InputSuggestionsMode;
                    single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                        let InputSuggestionsMode::CompletionSuggestions { completion_results, .. } = view.suggestions_mode_model().as_ref(ctx).mode() else {
                            return warpui::integration::AssertionOutcome::failure("No displayed completions".into());
                        };
                        warpui::async_assert!(completion_results.suggestions.iter().any(|candidate| candidate.suggestion.display.contains("First help"))
                            && completion_results.suggestions.iter().any(|candidate| candidate.suggestion.display.contains("Second help")))
                    })
                }),
        )
        .with_step(
            new_step_with_default_assertions("Accept a described match without inserting help text")
                .with_keystrokes(&["tab", "enter"])
                .add_assertion(integrated_input_is("warper_display alpha")),
        )
        .with_step(
            new_step_with_default_assertions("Complete a multiline command")
                .with_keystrokes(&["ctrl-u"])
                .with_typed_characters(&["echo first\ngit --from-user"])
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(
                    0,
                    "echo first\ngit --from-user-zsh ".into(),
                )),
        )
}

pub fn test_native_zsh_completions_preserve_paths() -> Builder {
    zsh_builder()
        .with_setup(|utils| {
            let dir = utils.test_dir();
            std::fs::create_dir(dir.join("completion-dir")).unwrap();
            std::fs::write(dir.join("completion-dir/hello world"), "").unwrap();
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("Complete an escaped path with its directory prefix")
                .with_typed_characters(&["cat completion-dir/hel"])
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(
                    0,
                    "cat completion-dir/hello\\ world ".into(),
                )),
        )
        .with_step(
            new_step_with_default_assertions("Complete a path inside double quotes")
                .with_keystrokes(&["ctrl-u"])
                .with_typed_characters(&["cat \"completion-dir/hel"])
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(
                    0,
                    "cat \"completion-dir/hello world\" ".into(),
                )),
        )
        .with_step(
            new_step_with_default_assertions("Preserve an existing quote and following argument")
                .with_keystrokes(&["ctrl-u"])
                .with_typed_characters(&["cat \"completion-dir/hel\" tail"])
                .with_keystrokes(&["left", "left", "left", "left", "left", "left", "tab"])
                .add_assertion(input_contains_string(
                    0,
                    "cat \"completion-dir/hello world\" tail".into(),
                )),
        )
        .with_step(
            new_step_with_default_assertions("Continue editing at zsh's completion cursor")
                .with_typed_characters(&["X"])
                .add_assertion(input_contains_string(
                    0,
                    "cat \"completion-dir/hello worldX\" tail".into(),
                )),
        )
}

pub fn test_native_zsh_completions_empty_then_menu() -> Builder {
    zsh_builder()
        .with_setup(|utils| {
            write_rc_files_for_test(
                utils.test_dir(),
                r#"
autoload -Uz compinit
compinit -D
zmodload zsh/complist
zstyle ':completion:*:*:*:*:*' menu select
_warper_test_git() { compadd -- --native-first --native-second --native-third --native-last; }
compdef _warper_test_git git
"#,
                [ShellRcType::Zsh],
            );
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("No shell matches leaves the input intact")
                .with_typed_characters(&["git --no-such-native-match"])
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(
                    0,
                    "git --no-such-native-match".into(),
                ))
                .add_assertion(tab_completions_menu_is_open(0, false)),
        )
        .with_step(
            new_step_with_default_assertions("A later request opens the existing popup")
                .with_keystrokes(&["ctrl-u"])
                .with_typed_characters(&["git --native-"])
                .with_keystrokes(&["tab"])
                .add_assertion(tab_completions_menu_is_open(0, true))
                .add_assertion(native_completions_contain(&[
                    "git --native-first",
                    "git --native-second",
                    "git --native-third",
                    "git --native-last",
                ])),
        )
        .with_step(
            new_step_with_default_assertions(
                "Typing narrows native results without accepting them",
            )
            .with_typed_characters(&["f"])
            .add_assertion(input_contains_string(0, "git --native-f".into()))
            .add_assertion(native_completion_count_is(1)),
        )
        .with_step(
            new_step_with_default_assertions("Accept a unique shell candidate")
                .with_keystrokes(&["tab"])
                .add_assertion(input_contains_string(0, "git --native-first ".into())),
        )
        .with_step(
            new_step_with_default_assertions("Clear the completed command")
                .with_keystrokes(&["ctrl-u"]),
        )
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo shell-still-works".into(),
            ExpectedExitStatus::Success,
            "shell-still-works",
        ))
}

fn native_completions_contain(
    expected: &'static [&'static str],
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |app, window_id| {
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        use warp::terminal::input::InputSuggestionsMode;
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            let suggestions = match view.suggestions_mode_model().as_ref(ctx).mode() {
                InputSuggestionsMode::CompletionSuggestions {
                    completion_results, ..
                } => &completion_results.suggestions,
                _ => {
                    return warpui::integration::AssertionOutcome::failure(
                        "native completion popup is closed".into(),
                    )
                }
            };
            warpui::async_assert!(
                expected.iter().all(|expected| suggestions
                    .iter()
                    .any(|suggestion| suggestion.replacement().trim_end() == *expected)),
                "Expected shell matches {expected:?}; got {suggestions:?}"
            )
        })
    }
}

fn native_completion_count_is(
    expected: usize,
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |app, window_id| {
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        use warp::terminal::input::InputSuggestionsMode;
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            let count = match view.suggestions_mode_model().as_ref(ctx).mode() {
                InputSuggestionsMode::CompletionSuggestions {
                    completion_results, ..
                } => completion_results.suggestions.len(),
                _ => 0,
            };
            warpui::async_assert_eq!(count, expected)
        })
    }
}

fn native_menu_stays_closed(
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    let mut started = None;
    let mut saw_open_menu = false;
    move |app, window_id| {
        use instant::Instant;
        use std::time::Duration;
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        let started = started.get_or_insert_with(Instant::now);
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            saw_open_menu |= !view.suggestions_mode_model().as_ref(ctx).is_closed();
            warpui::async_assert!(
                !saw_open_menu && started.elapsed() >= Duration::from_secs(1),
                "Typing must leave the popup closed until Tab is pressed"
            )
        })
    }
}

#[cfg(unix)]
fn native_menu_presentation_is(
    described_flags: bool,
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |app, window_id| {
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        use warp::terminal::input::InputSuggestionsMode;
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            let suggestions = view.input_suggestions().as_ref(ctx);
            let Some(layout) = suggestions.native_grid_layout() else {
                return warpui::integration::AssertionOutcome::failure("No native grid".into());
            };
            let viewport = ctx.element_position_by_id_at_last_frame(
                window_id,
                suggestions.native_grid_position_id(),
            );
            let completion_text = ctx.element_position_by_id_at_last_frame(
                window_id,
                suggestions.native_text_position_id(0),
            );
            let input_text = ctx.element_position_by_id_at_last_frame(
                window_id,
                view.editor_save_position_id(),
            );
            if !completion_text.zip(input_text).is_some_and(|(completion, input)| {
                (completion.min_x() - input.min_x()).abs() < 0.5
            }) {
                return warpui::integration::AssertionOutcome::failure(format!(
                    "Completion text must align with input text; completion={completion_text:?}, input={input_text:?}"
                ));
            }
            if described_flags {
                let InputSuggestionsMode::CompletionSuggestions {
                    completion_results, ..
                } = view.suggestions_mode_model().as_ref(ctx).mode()
                else {
                    return warpui::integration::AssertionOutcome::failure(
                        "No completion results".into(),
                    );
                };
                warpui::async_assert!(
                    layout.columns == 1
                        && completion_results
                            .suggestions
                            .iter()
                            .any(|candidate| candidate
                                .suggestion
                                .display
                                .contains("single column output"))
                        && completion_results
                            .suggestions
                            .iter()
                            .any(|candidate| candidate.suggestion.display.contains("long listing"))
                        && completion_results
                            .suggestions
                            .iter()
                            .all(|candidate| candidate.suggestion.display.contains("--"))
                        && viewport
                            .is_some_and(|bounds| bounds.width() > 200.),
                    "Expected vertical described flags; layout={layout:?}, viewport={viewport:?}, labels={:?}",
                    completion_results.suggestions.iter().map(|candidate| candidate.suggestion.display.as_str()).collect::<Vec<_>>()
                )
            } else {
                warpui::async_assert!(
                    suggestions.items().len() == 2
                        && layout.columns == 1
                        && layout.rows == 2
                        && viewport.is_some_and(|bounds| bounds.width() < 400.)
                )
            }
        })
    }
}

/// Compare identical Tab sequences in integrated input and a plain nested Zsh.
#[cfg(unix)]
pub fn test_native_zsh_tab_interactions_user_configuration() -> Builder {
    use warp::integration_testing::terminal::{
        assert_active_block_output_for_single_terminal_in_tab, execute_long_running_command,
    };
    use warpui::integration::TestStep;

    let mut builder = user_zsh_builder()
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "mkdir -p completion-fixture/alpha-one/child-one completion-fixture/alpha-one/child-two completion-fixture/alpha-two/other".into(),
            ExpectedExitStatus::Success,
            (),
        ));
    for (name, command) in [
        ("folder", "ls completion-fixture/al"),
        ("subfolder", "ls completion-fixture/alpha-one/chi"),
        ("flags", "ls -"),
    ] {
        builder = builder
            .with_step(
                new_step_with_default_assertions(&format!("Integrated {name}: type and Tab"))
                    .with_typed_characters(&[command])
                    .with_keystrokes(&["tab"])
                    .add_assertion(tab_completions_menu_is_open(0, name == "flags"))
                    .add_assertion(integrated_completion_state(
                        match name {
                            "folder" => "ls completion-fixture/alpha-",
                            "subfolder" => "ls completion-fixture/alpha-one/child-",
                            _ => "ls -",
                        },
                        false,
                        name == "flags",
                    ))
                    .with_take_screenshot(format!("integrated_{name}_tab1.png")),
            )
            .with_step(
                new_step_with_default_assertions(&format!("Integrated {name}: Tab again"))
                    .with_keystrokes(&["tab"])
                    .add_assertion(integrated_completion_state(
                        match name {
                            "folder" => "ls completion-fixture/alpha-",
                            "subfolder" => "ls completion-fixture/alpha-one/child-",
                            _ => "ls -",
                        },
                        false,
                        true,
                    ))
                    .add_assertion(native_menu_presentation_is(name == "flags"))
                    .with_take_screenshot(format!("integrated_{name}_tab2.png")),
            )
            .with_step(
                new_step_with_default_assertions(&format!("Integrated {name}: cycle with Tab"))
                    .with_keystrokes(&["tab"])
                    .add_assertion(integrated_completion_state(
                        match name {
                            "folder" => "ls completion-fixture/alpha-one/",
                            "subfolder" => "ls completion-fixture/alpha-one/child-one/",
                            _ => "ls -1",
                        },
                        true,
                        true,
                    ))
                    .with_take_screenshot(format!("integrated_{name}_tab3.png")),
            )
            .with_step(
                new_step_with_default_assertions("Clear integrated input")
                    .with_keystrokes(&["escape", "ctrl-u"]),
            );
    }
    builder = builder
        .with_step(
            new_step_with_default_assertions("Complete a unique parent directory")
                .with_typed_characters(&["ls completion-fixture/alpha-o"])
                .with_keystrokes(&["tab"])
                .add_assertion(integrated_input_is("ls completion-fixture/alpha-one/"))
                .add_assertion(tab_completions_menu_is_open(0, false)),
        )
        .with_step(
            new_step_with_default_assertions("Continue completing inside the parent directory")
                .with_typed_characters(&["chi"])
                .with_keystrokes(&["tab"])
                .add_assertion(integrated_completion_state(
                    "ls completion-fixture/alpha-one/child-",
                    false,
                    false,
                ))
                .with_take_screenshot("integrated_parent_then_child.png"),
        )
        .with_step(
            new_step_with_default_assertions("Navigate and accept a child without executing ls")
                .with_keystrokes(&["tab", "tab", "enter"])
                .add_assertion(integrated_input_is(
                    "ls completion-fixture/alpha-one/child-one/",
                ))
                .add_assertion(tab_completions_menu_is_open(0, false))
                .with_take_screenshot("integrated_accepted_child.png"),
        )
        .with_step(
            new_step_with_default_assertions("Complete an empty child directory")
                .with_keystrokes(&["tab"])
                .add_assertion(integrated_input_is(
                    "ls completion-fixture/alpha-one/child-one/",
                ))
                .add_assertion(tab_completions_menu_is_open(0, false)),
        )
        .with_step(
            new_step_with_default_assertions("Start a fresh rapid Tab sequence")
                .with_keystrokes(&["ctrl-u"]),
        )
        .with_step(
            new_step_with_default_assertions("Two rapid Tabs open selection without accepting")
                .with_typed_characters(&["ls completion-fixture/al"])
                .with_keystrokes(&["tab", "tab"])
                .add_assertion(integrated_completion_state(
                    "ls completion-fixture/alpha-",
                    false,
                    true,
                ))
                .with_take_screenshot("integrated_rapid_tabs.png"),
        )
        .with_step(
            new_step_with_default_assertions("Cancel the rapid Tab selection")
                .with_keystrokes(&["escape", "ctrl-u"]),
        )
        .with_step(execute_long_running_command(0, "zsh".into()))
        .with_step(
            TestStep::new("Wait for the actual nested Zsh configuration")
                .with_typed_characters(&["source ~/.warper-ui-observer.zsh"])
                .with_keystrokes(&["enter"])
                .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                    regex::Regex::new(r"(?s)plain-zsh-ready[\r\n]+zsh-test> ").unwrap(),
                    0,
                )),
        );
    let flag_description = regex::Regex::new(r"-1[ ]+--[ ]+single column output").unwrap();
    for (name, command) in [
        ("folder", "ls completion-fixture/al"),
        ("subfolder", "ls completion-fixture/alpha-one/chi"),
        ("flags", "ls -"),
    ] {
        let mut flag_description_assertion =
            assert_active_block_output_for_single_terminal_in_tab(flag_description.clone(), 0);
        builder = builder
            .with_step(
                TestStep::new(&format!("Plain Zsh {name}: type and Tab"))
                    .with_keystrokes(&["ctrl-u"])
                    .with_typed_characters(&[command])
                    .add_assertion(plain_zsh_buffer_is(command)),
            )
            .with_step(
                TestStep::new(&format!("Plain Zsh {name}: first Tab"))
                    .with_keystrokes(&["tab"])
                    .add_assertion(plain_zsh_buffer_is(match name {
                        "folder" => "ls completion-fixture/alpha-",
                        "subfolder" => "ls completion-fixture/alpha-one/child-",
                        _ => "ls -",
                    }))
                    .with_take_screenshot(format!("zsh_{name}_tab1.png")),
            )
            .with_step(
                TestStep::new(&format!("Plain Zsh {name}: Tab again"))
                    .with_keystrokes(&["tab"])
                    .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                        regex::Regex::new(&format!(
                            r"(?m)^zsh-test> {}\s*$",
                            regex::escape(match name {
                                "folder" => "ls completion-fixture/alpha-",
                                "subfolder" => "ls completion-fixture/alpha-one/child-",
                                _ => "ls -",
                            })
                        ))
                        .unwrap(),
                        0,
                    ))
                    .add_assertion(move |app, window_id| {
                        if name == "flags" {
                            flag_description_assertion(app, window_id)
                        } else {
                            warpui::integration::AssertionOutcome::Success
                        }
                    })
                    .with_take_screenshot(format!("zsh_{name}_tab2.png")),
            )
            .with_step(
                TestStep::new(&format!("Plain Zsh {name}: cycle with Tab"))
                    .with_keystrokes(&["tab"])
                    .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                        regex::Regex::new(&format!(
                            r"(?m)^zsh-test> {}\s*$",
                            regex::escape(match name {
                                "folder" => "ls completion-fixture/alpha-one/",
                                "subfolder" => "ls completion-fixture/alpha-one/child-one/",
                                _ => "ls -1",
                            })
                        ))
                        .unwrap(),
                        0,
                    ))
                    .with_take_screenshot(format!("zsh_{name}_tab3.png")),
            )
            .with_step(
                TestStep::new("Cancel the incomplete plain Zsh command")
                    .with_keystrokes(&["ctrl-c", "ctrl-c", "ctrl-u"]),
            );
    }
    builder.with_step(
        TestStep::new("Exit plain Zsh")
            .with_typed_characters(&["exit"])
            .with_keystrokes(&["enter"]),
    )
}

#[cfg(unix)]
fn plain_zsh_buffer_is(
    expected: &'static str,
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |_, _| {
        let buffer = std::fs::read_to_string(
            std::path::Path::new(&std::env::var_os("HOME").unwrap()).join(".zsh-ui-buffer"),
        )
        .unwrap_or_default();
        warpui::async_assert_eq!(buffer.trim_end_matches('\n'), expected)
    }
}

#[cfg(unix)]
fn integrated_completion_state(
    expected: &'static str,
    selected: bool,
    menu_open: bool,
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |app, window_id| {
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        use warp::terminal::input::InputSuggestionsMode;
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            let buffer = view.buffer_text(ctx);
            let item = view.input_suggestions().as_ref(ctx).get_selected_item_text();
            let mode = view.suggestions_mode_model().as_ref(ctx).mode();
            warpui::async_assert!(
                buffer.trim_end() == expected && (!menu_open || item.is_some() == selected) && if menu_open {
                    matches!(mode, InputSuggestionsMode::CompletionSuggestions { .. })
                } else {
                    matches!(mode, InputSuggestionsMode::Closed)
                },
                "Expected buffer {expected:?}, selected={selected}; got {buffer:?}, item={item:?}, mode={mode:?}"
            )
        })
    }
}

fn integrated_input_is(
    expected: &'static str,
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |app, window_id| {
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            warpui::async_assert_eq!(view.buffer_text(ctx).trim_end(), expected)
        })
    }
}

/// The maintainer's real Zsh controls whether large lists require confirmation.
#[cfg(unix)]
pub fn test_native_zsh_large_list_user_configuration() -> Builder {
    use warp::integration_testing::{
        terminal::{
            assert_active_block_output_for_single_terminal_in_tab, execute_long_running_command,
        },
        view_getters::single_input_view_for_tab,
    };
    use warpui::integration::TestStep;

    user_zsh_builder()
        .with_step(
            TestStep::new("Create a directory with many differently named subdirectories")
                .with_action(|_, _, _| {
                    let root = std::path::PathBuf::from(std::env::var_os("HOME").unwrap())
                        .join("completion-many");
                    for index in 0..200 {
                        std::fs::create_dir_all(root.join(format!(
                            "{}-directory-{index:03}",
                            char::from(b'a' + (index % 26) as u8)
                        )))
                        .unwrap();
                    }
                }),
        )
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "cd completion-many".into(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Tab asks before listing the real Zsh matches")
                .with_typed_characters(&["ls "])
                .with_keystrokes(&["tab"])
                .add_assertion(native_confirmation_is(true))
                .add_assertion(integrated_input_is("ls"))
                .with_take_screenshot("integrated_question.png"),
        )
        .with_step(
            new_step_with_default_assertions("Decline with n and preserve the command")
                .with_typed_characters(&["n"])
                .add_assertion(native_confirmation_is(false))
                .add_assertion(tab_completions_menu_is_open(0, false))
                .add_assertion(integrated_input_is("ls"))
                .with_take_screenshot("integrated_declined.png"),
        )
        .with_step(
            new_step_with_default_assertions("Ask again after declining")
                .with_keystrokes(&["tab"])
                .add_assertion(native_confirmation_is(true)),
        )
        .with_step(
            new_step_with_default_assertions("Accept with y and display multiple columns")
                .with_typed_characters(&["y"])
                .add_assertion(native_confirmation_is(false))
                .add_assertion(tab_completions_menu_is_open(0, true))
                .add_assertion(integrated_input_is("ls"))
                .add_named_assertion("many entries form a column grid", |app, window_id| {
                    single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                        let suggestions = view.input_suggestions().as_ref(ctx);
                        let layout = suggestions.native_grid_layout().unwrap();
                        warpui::async_assert!(
                            layout.columns > 1
                                && layout.rows > 1
                                && suggestions.items().len() == 200
                        )
                    })
                })
                .with_take_screenshot("integrated_columns.png"),
        )
        .with_step(
            new_step_with_default_assertions(
                "Tab starts selection and arrows move between columns",
            )
            .with_keystrokes(&["tab", "right"])
            .add_named_assertion("right selects the next column", |app, window_id| {
                single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                    let suggestions = view.input_suggestions().as_ref(ctx);
                    let layout = suggestions.native_grid_layout().unwrap();
                    let expected = suggestions.items()[layout.rows].text();
                    warpui::async_assert_eq!(suggestions.get_selected_item_text(), Some(expected))
                })
            })
            .with_take_screenshot("integrated_column_navigation.png"),
        )
        .with_step(
            new_step_with_default_assertions("Navigate to the final entry and scroll the grid")
                .with_keystrokes(&["left", "shift-tab"])
                .add_assertion(tab_completions_menu_is_open(0, true))
                .add_named_assertion(
                    "the final candidate is selected and visible",
                    |app, window_id| {
                        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                            let suggestions = view.input_suggestions().as_ref(ctx);
                            let index = suggestions.items().len() - 1;
                            let expected = suggestions.items()[index].text();
                            let viewport = ctx.element_position_by_id_at_last_frame(
                                window_id,
                                suggestions.native_grid_position_id(),
                            );
                            let cell = ctx.element_position_by_id_at_last_frame(
                                window_id,
                                warp::input_suggestions::InputSuggestions::position_id_at_index(
                                    index,
                                ),
                            );
                            warpui::async_assert!(
                                suggestions.get_selected_item_text() == Some(expected)
                                    && viewport
                                        .zip(cell)
                                        .is_some_and(|(viewport, cell)| cell.min_y()
                                            >= viewport.min_y()
                                            && cell.max_y() <= viewport.max_y())
                            )
                        })
                    },
                )
                .with_take_screenshot("integrated_scrolled.png"),
        )
        .with_step(
            new_step_with_default_assertions("Clear the menu and request the list again")
                .with_keystrokes(&["escape", "ctrl-u"])
                .with_typed_characters(&["ls "])
                .with_keystrokes(&["tab"])
                .add_assertion(native_confirmation_is(true)),
        )
        .with_step(
            new_step_with_default_assertions("Enter declines the question without executing ls")
                .with_keystrokes(&["enter"])
                .add_assertion(native_confirmation_is(false))
                .add_assertion(tab_completions_menu_is_open(0, false))
                .add_assertion(integrated_input_is("ls")),
        )
        .with_step(
            new_step_with_default_assertions("Prepare the plain Zsh comparison")
                .with_keystrokes(&["ctrl-u"]),
        )
        .with_step(execute_long_running_command(0, "zsh".into()))
        .with_step(
            TestStep::new("Load the real nested Zsh and observe its line editor")
                .with_typed_characters(&["source ~/.warper-ui-observer.zsh"])
                .with_keystrokes(&["enter"])
                .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                    regex::Regex::new(r"(?s)plain-zsh-ready[\r\n]+zsh-test> ").unwrap(),
                    0,
                )),
        )
        .with_step(
            TestStep::new("Type ls in the actual native line editor")
                .with_typed_characters(&["ls "])
                .add_assertion(plain_zsh_buffer_is("ls ")),
        )
        .with_step(
            TestStep::new("Native Zsh asks before printing the large list")
                .with_keystrokes(&["tab"])
                .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                    regex::Regex::new(r"zsh: do you wish to see all \d+ possibilities").unwrap(),
                    0,
                ))
                .with_take_screenshot("zsh_question.png"),
        )
        .with_step(
            TestStep::new("Accept the native Zsh list with y")
                .with_typed_characters(&["y"])
                .add_assertion(assert_active_block_output_for_single_terminal_in_tab(
                    regex::Regex::new(r"a-directory-000/.*[ ]{2,}.*directory-\d{3}/").unwrap(),
                    0,
                ))
                .with_take_screenshot("zsh_columns.png"),
        )
        .with_step(
            TestStep::new("Clear the native command line before exit")
                .with_keystrokes(&["ctrl-u"])
                .add_assertion(plain_zsh_buffer_is("")),
        )
        .with_step(
            TestStep::new("Exit native Zsh and return to Warper input")
                .with_typed_characters(&["exit"])
                .with_keystrokes(&["enter"])
                .add_assertion(
                    warp::integration_testing::terminal::assert_no_block_executing(0, 0),
                ),
        )
}

#[cfg(unix)]
fn native_confirmation_is(
    expected: bool,
) -> impl FnMut(&mut warpui::App, warpui::WindowId) -> warpui::integration::AssertionOutcome {
    move |app, window_id| {
        use warp::integration_testing::view_getters::single_input_view_for_tab;
        single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
            warpui::async_assert_eq!(
                view.input_suggestions()
                    .as_ref(ctx)
                    .native_confirmation()
                    .is_some(),
                expected
            )
        })
    }
}

pub fn test_native_zsh_pending_completions() -> Builder {
    pending_completions_test(
        zsh_builder().with_step(wait_until_bootstrapped_single_pane_for_tab(0)),
    )
}

#[cfg(unix)]
pub fn test_native_zsh_pending_completions_user_configuration() -> Builder {
    pending_completions_test(user_zsh_builder())
}

fn pending_completions_test(builder: Builder) -> Builder {
    use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};
    use warp::{
        integration_testing::view_getters::single_terminal_view_for_tab,
        terminal::model_events::ModelEvent,
    };
    use warpui::integration::TestStep;

    let completed = Rc::new(Cell::new(0));
    let observed = completed.clone();
    let after_refresh = completed.clone();
    let mut builder = builder
        .with_step(
            TestStep::new("Install slow completion fixture").with_action(|_, _, _| {
                std::fs::write(
                    PathBuf::from(std::env::var_os("HOME").unwrap()).join("slow-completer.zsh"),
                    r#"
_warper_pending_complete() {
  if [[ -e "$HOME/completion-hold" ]]; then
    print started > "$HOME/completion-started"
    while [[ -e "$HOME/completion-hold" ]]; do command sleep 0.01; done
  fi
  compadd -- alpha beta
}
warper_pending_test() {
  print -r -- "$1" >> "$HOME/completion-executed"
  print -r -- "executed:$1"
}
compdef _warper_pending_complete warper_pending_test
"#,
                )
                .unwrap();
            }),
        )
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "source ~/slow-completer.zsh".into(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            TestStep::new("Observe actual shell completion responses").with_action(
                move |app, window_id, _| {
                    let events = single_terminal_view_for_tab(app, window_id, 0)
                        .read(app, |view, _| view.model_event_dispatcher().clone());
                    app.update(|ctx| {
                        ctx.subscribe_to_model(&events, {
                            let observed = observed.clone();
                            move |_, event, _| {
                                if matches!(event, ModelEvent::CompletionsFinished(_)) {
                                    observed.set(observed.get() + 1);
                                }
                            }
                        })
                    });
                },
            ),
        )
        .with_step(
            new_step_with_default_assertions("Open the native completion menu")
                .with_typed_characters(&["warper_pending_test "])
                .with_keystrokes(&["tab"])
                .add_assertion(tab_completions_menu_is_open(0, true))
                .add_named_assertion("the shell returned the initial matches", move |_, _| {
                    warpui::async_assert_eq!(completed.get(), 1)
                }),
        )
        .with_step(
            TestStep::new("Block a refresh in the real Zsh completer")
                .with_action(|_, _, _| {
                    std::fs::write(
                        PathBuf::from(std::env::var_os("HOME").unwrap()).join("completion-hold"),
                        "",
                    )
                    .unwrap();
                })
                .with_typed_characters(&["a"])
                .add_named_assertion(
                    "the shell is waiting inside the completion function",
                    |_, _| {
                        warpui::async_assert!(PathBuf::from(std::env::var_os("HOME").unwrap())
                            .join("completion-started")
                            .is_file())
                    },
                ),
        )
        .with_step(
            TestStep::new("Dismiss the pending refresh before releasing the shell")
                .with_keystrokes(&["escape"])
                .with_action(|_, _, _| {
                    std::fs::remove_file(
                        PathBuf::from(std::env::var_os("HOME").unwrap()).join("completion-hold"),
                    )
                    .unwrap();
                })
                .add_named_assertion(
                    "the dismissed request still finishes in the shell",
                    move |_, _| warpui::async_assert_eq!(after_refresh.get(), 2),
                ),
        )
        .with_step(
            new_step_with_default_assertions("A delayed response cannot reopen the dismissed menu")
                .set_timeout(Duration::from_secs(5))
                .add_assertion(native_menu_stays_closed())
                .add_assertion(integrated_input_is("warper_pending_test a"))
                .with_take_screenshot("dismissed_refresh.png"),
        )
        .with_step(
            new_step_with_default_assertions("Clear the dismissed input")
                .with_keystrokes(&["ctrl-u"]),
        );

    for (name, keys) in [
        ("two_enters", vec!["tab", "tab", "enter", "enter"]),
        (
            "interleaved",
            vec!["tab", "tab", "enter", "tab", "enter", "enter"],
        ),
    ] {
        builder = builder
            .with_step(TestStep::new(&format!("Hold the shell while sending {name}"))
                .with_action(|_, _, _| {
                    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
                    std::fs::remove_file(home.join("completion-started")).unwrap();
                    std::fs::write(home.join("completion-executed"), "").unwrap();
                    std::fs::write(home.join("completion-hold"), "").unwrap();
                })
                .with_typed_characters(&["warper_pending_test "])
                .with_keystrokes(&keys)
                .add_named_assertion("the keystrokes precede the shell response", |_, _| {
                    warpui::async_assert!(PathBuf::from(std::env::var_os("HOME").unwrap()).join("completion-started").is_file())
                }))
            .with_step(new_step_with_default_assertions(&format!("Release the completer and execute {name}"))
                .with_action(|_, _, _| {
                    std::fs::remove_file(PathBuf::from(std::env::var_os("HOME").unwrap()).join("completion-hold")).unwrap();
                })
                .set_timeout(Duration::from_secs(5))
                .add_named_assertion("the selected command actually executed once", |_, _| {
                    let executed = std::fs::read_to_string(PathBuf::from(std::env::var_os("HOME").unwrap()).join("completion-executed")).unwrap();
                    warpui::async_assert_eq!(executed, "alpha\n")
                })
                .add_assertion(warp::integration_testing::terminal::assert_command_executed_for_single_terminal_in_tab(0, "warper_pending_test alpha".into()))
                .with_take_screenshot(format!("{name}_executed.png")));
    }
    builder
}
