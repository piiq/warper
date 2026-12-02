pub mod commands;
pub mod parser;

pub enum ControlModeEvent {
    /// This event is sent when the control mode has started
    /// we don't have enough info from the tmux output to know
    /// the primary pane or window yet.
    Starting,
    /// Control Mode will inform us of the primary pane and window,
    /// at which point we can safely direct input to the appropriate
    /// panel.
    ControlModeReady {
        primary_window: u32,
        primary_pane: u32,
    },
    /// This event is sent when Control Mode informs us of pane output
    /// that is coming from a pane which is not the primary pane.
    BackgroundPaneOutput { pane: u32, byte: u8 },
    /// This event is sent when Control Mode has been exited.
    Exited,
}

pub fn format_input(pane: u32, input: &[u8]) -> String {
    let mut formatted = String::new();

    for chunk in input.chunks(1000) {
        formatted.push_str(&format!("send-keys -Ht %{pane}"));
        for byte in chunk {
            formatted.push_str(&format!(" {byte:X}"));
        }
        formatted.push('\n');
    }
    formatted
}
