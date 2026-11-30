use std::path::Path;
use std::process::Child;
use std::process::Command;
use std::process::Output;
use std::process::Stdio;
use std::thread::JoinHandle;

use crate::report::GateError;
use crate::workspace::active_children::ActiveChild;
use crate::workspace::process::collect_stderr;
use crate::workspace::process::describe_command;
use crate::workspace::process::discard_child;
use crate::workspace::process::ensure_accepted_exit;
use crate::workspace::process::join_stderr_drain;
use crate::workspace::process::read_or_discard;
use crate::workspace::process::start_stderr_drain;

const MAXIMUM_STDOUT_BYTES: usize = 8 * 1024 * 1024;
const BYTES_READ_TO_DETECT_OVERFLOW: usize = MAXIMUM_STDOUT_BYTES + 1;

#[derive(Debug, Clone, Copy)]
pub struct IsolatedCommand<'a> {
    pub program: &'a str,
    pub arguments: &'a [&'a str],
    pub accepted_exit_codes: &'a [i32],
    pub environment: &'a [(String, String)],
}

#[derive(Debug)]
pub struct CommandCapture {
    pub stdout: String,
    pub stderr: String,
}

pub fn capture_isolated_command(
    directory: &Path,
    command: &IsolatedCommand<'_>,
) -> Result<CommandCapture, GateError> {
    let description = describe_command(command.program, command.arguments);
    let output = run_isolated(directory, command, &description)?;
    ensure_accepted_exit(&output, command.accepted_exit_codes, description)?;
    Ok(CommandCapture {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn run_isolated(
    directory: &Path,
    command: &IsolatedCommand<'_>,
    description: &str,
) -> Result<Output, GateError> {
    let mut child = spawn_isolated(directory, command, description)?;
    let _registration = ActiveChild::register(child.id());
    let mut stderr_drain = start_stderr_drain(&mut child);
    let stdout = read_stdout_within_limit(&mut child, &mut stderr_drain, description)?;
    if stdout.len() > MAXIMUM_STDOUT_BYTES {
        discard_child(child, stderr_drain, description)?;
        return Err(GateError::OutputTooLarge {
            command: description.to_owned(),
            limit: MAXIMUM_STDOUT_BYTES,
        });
    }
    wait_for_output(child, stdout, stderr_drain, description)
}

fn read_stdout_within_limit(
    child: &mut Child,
    stderr_drain: &mut Option<JoinHandle<Vec<u8>>>,
    description: &str,
) -> Result<Vec<u8>, GateError> {
    read_or_discard(child, BYTES_READ_TO_DETECT_OVERFLOW, description).inspect_err(|_| {
        join_stderr_drain(stderr_drain.take());
    })
}

fn wait_for_output(
    mut child: Child,
    stdout: Vec<u8>,
    stderr_drain: Option<JoinHandle<Vec<u8>>>,
    description: &str,
) -> Result<Output, GateError> {
    let status = match child.wait() {
        Ok(status) => status,
        Err(source) => return abandon_after_wait_failure(child, stderr_drain, description, source),
    };
    Ok(Output {
        status,
        stdout,
        stderr: collect_stderr(stderr_drain),
    })
}

fn abandon_after_wait_failure(
    child: Child,
    stderr_drain: Option<JoinHandle<Vec<u8>>>,
    description: &str,
    source: std::io::Error,
) -> Result<Output, GateError> {
    discard_child(child, stderr_drain, description)?;
    Err(GateError::RunCommand {
        command: description.to_owned(),
        source,
    })
}

fn spawn_isolated(
    directory: &Path,
    command: &IsolatedCommand<'_>,
    description: &str,
) -> Result<std::process::Child, GateError> {
    Command::new(command.program)
        .args(command.arguments)
        .current_dir(directory)
        .env_clear()
        .envs(command.environment.iter().map(|(key, value)| (key, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| GateError::RunCommand {
            command: description.to_owned(),
            source,
        })
}
