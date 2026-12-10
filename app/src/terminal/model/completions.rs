use anyhow::{ensure, Context};
use warp_completer::completer::{Match, MatchedSuggestion, Suggestion, SuggestionType};

/// A completion result that was produced natively by the shell.
#[derive(Clone, Debug)]
pub struct ShellCompletion {
    replacement: String,
    cursor_offset: usize,
    list_info: Option<NativeCompletionListInfo>,
    display: Option<String>,
}

/// Listing policy and geometry reported by the running Zsh completion system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCompletionListInfo {
    pub requires_confirmation: bool,
    pub matches: usize,
    pub lines: usize,
    pub rows_first: bool,
    pub single_column: bool,
}

impl ShellCompletion {
    pub fn from_encoded_buffers(encoded: &str) -> anyhow::Result<Vec<Self>> {
        Self::decode_buffers(encoded, false)
    }

    pub fn from_encoded_candidates(encoded: &str) -> anyhow::Result<Vec<Self>> {
        Self::decode_buffers(encoded, true)
    }

    fn decode_buffers(encoded: &str, with_display: bool) -> anyhow::Result<Vec<Self>> {
        let buffers = String::from_utf8(hex::decode(encoded)?)?;
        let fields: Vec<_> = buffers.split_terminator('\0').collect();
        let fields_per_candidate = if with_display { 3 } else { 2 };
        ensure!(
            fields.len() % fields_per_candidate == 0,
            "Incomplete shell completion buffer"
        );
        fields
            .chunks_exact(fields_per_candidate)
            .map(|fields| {
                let cursor: usize = fields[0].parse()?;
                let name = fields[1];
                let cursor_offset = name
                    .char_indices()
                    .map(|(index, _)| index)
                    .chain(std::iter::once(name.len()))
                    .nth(cursor)
                    .context("Shell completion cursor is outside its buffer")?;
                Ok(Self {
                    replacement: name.into(),
                    cursor_offset,
                    list_info: None,
                    display: fields
                        .get(2)
                        .filter(|display| !display.is_empty())
                        .map(|display| display.trim_end().to_string()),
                })
            })
            .collect()
    }

    pub fn list_info(&self) -> Option<NativeCompletionListInfo> {
        self.list_info
    }

    pub fn into_unambiguous(mut self, list_info: NativeCompletionListInfo) -> Self {
        self.list_info = Some(list_info);
        self
    }
}

impl From<ShellCompletion> for MatchedSuggestion {
    fn from(value: ShellCompletion) -> Self {
        let mut suggestion = Suggestion::with_same_display_and_replacement(
            value.replacement,
            None,
            SuggestionType::Argument,
            Default::default(),
        );
        suggestion.cursor_offset = Some(value.cursor_offset);
        if let Some(display) = value.display {
            suggestion.display = display.into();
        }
        MatchedSuggestion::new(
            suggestion,
            Match::Prefix {
                is_case_sensitive: false,
            },
        )
    }
}

#[cfg(test)]
#[path = "completions_tests.rs"]
mod tests;
