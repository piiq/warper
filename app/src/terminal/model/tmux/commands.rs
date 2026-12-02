use crate::util::parse_ascii_u32;
use lazy_static::lazy_static;
use regex::bytes::Regex;

// The below strings are used as a tag/prefix at the beginning of a response
// from tmux to determine the type of response. These strings must be unique
// and should not contain any special characters (alpha-num, dash, underline,
// and space are acceptable).
// This is because the response is parsed using regex, as well as to avoid
// messing up tmux's shell-like parsing.
const PRIMARY_WINDOW_PANE_PREFIX: &str = "primary window pane";

#[derive(Clone, Debug)]
pub enum TmuxCommand {
    /// Gets the window id and pane id of the primary window pane.
    GetPrimaryWindowPane,
    /// Refreshes the client in Control Mode, at a target size of rows and cols.
    UpdateClientSize { num_rows: usize, num_cols: usize },
}

impl TmuxCommand {
    pub fn get_command_string(&self) -> String {
        // All commands must end with `\n`
        match self {
            TmuxCommand::GetPrimaryWindowPane => format!(
                "list-panes -F \"#{{?pane_active,{PRIMARY_WINDOW_PANE_PREFIX}: ,}}#{{window_id}} #{{pane_id}}\"\n"
            ),
            TmuxCommand::UpdateClientSize { num_rows, num_cols } => {
                format!("refresh-client -C {num_cols},{num_rows}\n")
            }
        }
    }
}

pub enum TmuxCommandResponse {
    SetPrimaryWindowPane { window_id: u32, pane_id: u32 },
}

pub fn parse_command(line: Vec<u8>) -> Option<TmuxCommandResponse> {
    lazy_static! {
        pub static ref PRIMARY_WINDOW_PANE_REGEX: Regex = {
            let pattern =
                format!(r"^{PRIMARY_WINDOW_PANE_PREFIX}: @([[:digit:]]+) %([[:digit:]]+)$");
            Regex::new(&pattern).expect("invalid regex")
        };
    }

    if let Some(captures) = PRIMARY_WINDOW_PANE_REGEX.captures(&line) {
        let window_id: u32 = parse_ascii_u32(&captures[1])
            .expect("impossible: encountered non-ASCII digit in ASCII digit pattern");
        let pane_id: u32 = parse_ascii_u32(&captures[2])
            .expect("impossible: encountered non-ASCII digit in ASCII digit pattern");
        return Some(TmuxCommandResponse::SetPrimaryWindowPane { window_id, pane_id });
    }
    None
}
