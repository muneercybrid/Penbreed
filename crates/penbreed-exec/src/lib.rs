//! Penbreed Execution Engine.

use tokio::process::Command;
use std::process::Stdio;
use tokio_util::sync::CancellationToken;

#[derive(Debug, serde::Serialize)]
pub struct CommandResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub async fn run_command(
    binary: &str,
    args: &[&str],
    timeout_secs: u64,
    cancel_token: CancellationToken,
) -> Result<CommandResult, String> {
    tracing::info!(binary = %binary, args = ?args, "Executing command");

    let child = Command::new(binary)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {}", binary, e))?;

    let timeout = tokio::time::sleep(std::time::Duration::from_secs(timeout_secs));
    tokio::pin!(timeout);

    tokio::select! {
        output_result = child.wait_with_output() => {
            match output_result {
                Ok(output) => Ok(CommandResult {
                    exit_code: output.status.code(),
                    stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                    stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                }),
                Err(e) => Err(format!("Process error: {}", e)),
            }
        },
        _ = timeout => Err(format!("Command timed out after {} seconds", timeout_secs)),
        _ = cancel_token.cancelled() => Err("Command cancelled by user".to_string()),
    }
}
