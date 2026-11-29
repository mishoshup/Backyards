use crate::report::{GateError, write_report_line};
use crate::review::ReviewerMode;
use crate::review::diff::resolve_merge_base_commit;
use crate::review::error::ReviewError;
use crate::review::model::{ReviewAnswer, Violation};
use crate::review::pipeline::ReviewContext;
use crate::review::post::{ValidationOutcome, validate_answer};
use crate::review::removal::keep_output_unless_removal_failed;
use crate::review::roast::core_prompts::load_core_prompts;
use crate::review::roast::error::RoastError;
use crate::review::roast::findings::parse_roast_violations;
use crate::review::roast::pinned::{API_KEY_VARIABLE, ROAST_PROGRAM, ROAST_VERSION};
use crate::review::roast::prompts::compose_prompts;
use crate::review::roast::rule_check::drop_invented_rule_identifiers;
use crate::review::roast::workspace::{RoastSettings, RoastWorkspace};
use crate::workspace::{
    CommandCapture, IsolatedCommand, Repository, capture_command, capture_isolated_command,
};

const ENDPOINT_VARIABLE: &str = "REVIEW_BASE_URL";
const DEFAULT_ENDPOINT: &str = "https://api.commandcode.ai/provider/v1";
const FORWARDED_VARIABLES: [&str; 11] = [
    "PATH",
    "HOME",
    "TMPDIR",
    API_KEY_VARIABLE,
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
];
const ACCEPTED_EXIT_CODES: [i32; 2] = [0, 1];
const FINDER_DEADLINE: &str = "15m";

#[derive(Debug, Clone)]
pub struct RoastOptions {
    pub base_reference: String,
    pub model: String,
}

pub fn run_roast_review(
    repository: &Repository,
    options: &RoastOptions,
    context: &ReviewContext<'_>,
) -> Result<ValidationOutcome, GateError> {
    ensure_pinned_version(repository)?;
    let environment = build_environment()?;
    let workspace = prepare_workspace(options, context)?;
    let capture = run_roast(repository, options, &workspace, &environment);
    let removal = workspace.remove();
    let capture = combine_removal(capture, removal)?;
    validate_roast_output(&capture, context)
}

fn ensure_pinned_version(repository: &Repository) -> Result<(), GateError> {
    let reported = capture_command(repository.root(), ROAST_PROGRAM, &["--version"], &[0])?;
    if reported
        .split_whitespace()
        .any(|token| token == ROAST_VERSION)
    {
        return Ok(());
    }
    Err(RoastError::VersionMismatch {
        expected: ROAST_VERSION.to_owned(),
        actual: reported.trim().to_owned(),
    }
    .into())
}

fn build_environment() -> Result<Vec<(String, String)>, GateError> {
    ensure_api_key_is_set()?;
    FORWARDED_VARIABLES
        .iter()
        .filter_map(|name| read_variable(name).transpose())
        .collect()
}

fn ensure_api_key_is_set() -> Result<(), GateError> {
    std::env::var(API_KEY_VARIABLE)
        .map(drop)
        .map_err(|error| ReviewError::unusable_environment(API_KEY_VARIABLE, &error).into())
}

fn read_variable(name: &'static str) -> Result<Option<(String, String)>, GateError> {
    match std::env::var(name) {
        Ok(value) => Ok(Some((name.to_owned(), value))),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(ReviewError::unusable_environment(name, &error).into()),
    }
}

fn prepare_workspace(
    options: &RoastOptions,
    context: &ReviewContext<'_>,
) -> Result<RoastWorkspace, GateError> {
    let core = load_core_prompts()?;
    let prompts = compose_prompts(&core, &context.rules)?;
    RoastWorkspace::create(&prompts, &build_settings(options)?)
}

fn build_settings(options: &RoastOptions) -> Result<RoastSettings, GateError> {
    Ok(RoastSettings {
        endpoint: read_endpoint()?,
        model: options.model.clone(),
    })
}

fn read_endpoint() -> Result<String, GateError> {
    let configured = read_variable(ENDPOINT_VARIABLE)?
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    Ok(configured.unwrap_or_else(|| DEFAULT_ENDPOINT.to_owned()))
}

fn run_roast(
    repository: &Repository,
    options: &RoastOptions,
    workspace: &RoastWorkspace,
    environment: &[(String, String)],
) -> Result<CommandCapture, GateError> {
    let config_path = workspace.config_path();
    let config_text = config_path.to_string_lossy();
    let merge_base = resolve_merge_base_commit(repository, &options.base_reference)?;
    capture_isolated_command(
        repository.root(),
        &IsolatedCommand {
            program: ROAST_PROGRAM,
            arguments: &[
                "review",
                "--config",
                &config_text,
                "--mode",
                "code",
                "--base",
                &merge_base,
                "--interactive",
                "--deadline",
                FINDER_DEADLINE,
                "--format",
                "json",
                "--error-format",
                "json",
            ],
            accepted_exit_codes: &ACCEPTED_EXIT_CODES,
            environment,
        },
    )
}

fn combine_removal(
    output: Result<CommandCapture, GateError>,
    removal: Result<(), GateError>,
) -> Result<CommandCapture, GateError> {
    keep_output_unless_removal_failed("the roast output", output, removal)
}

fn parse_or_report_diagnostics(capture: &CommandCapture) -> Result<Vec<Violation>, GateError> {
    parse_roast_violations(&capture.stdout).map_err(|failure| {
        report_roast_diagnostics(&capture.stderr);
        failure.into()
    })
}

fn report_roast_diagnostics(diagnostics: &str) {
    if !diagnostics.trim().is_empty() {
        drop(write_report_line(&format!(
            "roast diagnostics: {}",
            diagnostics.trim()
        )));
    }
}

fn validate_roast_output(
    capture: &CommandCapture,
    context: &ReviewContext<'_>,
) -> Result<ValidationOutcome, GateError> {
    let violations = parse_or_report_diagnostics(capture)?;
    let outcome = validate_answer(
        ReviewAnswer { violations },
        ReviewerMode::Holistic,
        &context.added,
        &context.rules,
    );
    Ok(drop_invented_rule_identifiers(outcome, &context.rules))
}
