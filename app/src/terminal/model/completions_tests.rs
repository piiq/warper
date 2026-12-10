use super::*;
use warp_completer::completer::{MatchStrategy, SuggestionResults};

#[test]
fn shell_buffers_preserve_quoting_whitespace_and_order() {
    let buffers = "0\0echo ready; cli --file=dir/hello\\ world \0\
        0\0echo ready\ncli '漢字 file' \0";
    let completions = ShellCompletion::from_encoded_buffers(&hex::encode(buffers)).unwrap();
    let results = SuggestionResults {
        replacement_span: (0, 3).into(),
        suggestions: completions.into_iter().map(Into::into).collect(),
        match_strategy: MatchStrategy::Shell,
    };
    let replacements: Vec<_> = results
        .filter_by_query("cli", &['/'])
        .map(|result| result.suggestion.replacement.as_str())
        .collect();
    assert_eq!(
        replacements,
        vec![
            "echo ready; cli --file=dir/hello\\ world ",
            "echo ready\ncli '漢字 file' "
        ]
    );
}

#[test]
fn invalid_shell_buffer_encoding_is_rejected() {
    assert!(ShellCompletion::from_encoded_buffers("zz").is_err());
    assert!(ShellCompletion::from_encoded_buffers("ff").is_err());
    assert!(ShellCompletion::from_encoded_buffers(&hex::encode("0\0")).is_err());
    assert!(ShellCompletion::from_encoded_buffers(&hex::encode("20\0abc\0")).is_err());
}

#[test]
fn shell_cursor_offsets_use_utf8_byte_boundaries() {
    let completions =
        ShellCompletion::from_encoded_buffers(&hex::encode("7\0echo 漢字 after\0")).unwrap();
    let suggestion = MatchedSuggestion::from(completions.into_iter().next().unwrap());
    assert_eq!(suggestion.suggestion.cursor_offset, Some("echo 漢字".len()));
}

#[test]
fn shell_display_descriptions_never_become_inserted_text() {
    let completions = ShellCompletion::from_encoded_candidates(&hex::encode(
        "5\0ls -1 \0-1  -- single column output\0",
    ))
    .unwrap();
    let suggestion = MatchedSuggestion::from(completions.into_iter().next().unwrap());
    assert_eq!(suggestion.replacement(), "ls -1 ");
    assert_eq!(
        suggestion.suggestion.display.as_str(),
        "-1  -- single column output"
    );
    assert_eq!(suggestion.suggestion.cursor_offset, Some(5));
    assert!(ShellCompletion::from_encoded_candidates(&hex::encode("0\0ls\0")).is_err());
}
