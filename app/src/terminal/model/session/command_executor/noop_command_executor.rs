use std::collections::HashMap;

use anyhow::{anyhow, Result};
use async_trait::async_trait;

use crate::terminal::shell::Shell;

use super::{CommandExecutor, CommandOutput, ExecuteCommandOptions};

/// A completion executor used when in-band generators are disabled or local TTY support is absent.
#[derive(Debug, Default)]
pub struct NoOpCommandExecutor {}

impl NoOpCommandExecutor {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl CommandExecutor for NoOpCommandExecutor {
    async fn execute_command(
        &self,
        _command: &str,
        _shell: &Shell,
        _current_directory_path: Option<&str>,
        _environment_variables: Option<HashMap<String, String>>,
        _execute_command_options: ExecuteCommandOptions,
    ) -> Result<CommandOutput> {
        Err(anyhow!(
            "Did not execute command; using NoOpCommandExecutor"
        ))
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn supports_parallel_command_execution(&self) -> bool {
        false
    }
}
