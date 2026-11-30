use clap::{Args, Subcommand};

use crate::report::GateError;
use crate::review::local::{LocalOptions, run_local_review};
use crate::review::runner::ReviewRunner;
use crate::workspace::Repository;

#[derive(Debug, Subcommand)]
pub enum ReviewTask {
    /// Review the working tree against a base reference with a local model
    Local(LocalArguments),
}

#[derive(Debug, Args)]
pub struct LocalArguments {
    #[arg(long, env = "BASE_REFERENCE", default_value = "origin/main")]
    base: String,
    #[arg(
        long,
        env = "LOCAL_REVIEW_RUNNER",
        value_enum,
        default_value = "opencode"
    )]
    runner: ReviewRunner,
    #[arg(long, env = "LOCAL_REVIEW_MODEL")]
    model: Option<String>,
}

impl From<&LocalArguments> for LocalOptions {
    fn from(arguments: &LocalArguments) -> Self {
        Self {
            base_reference: arguments.base.clone(),
            model: arguments
                .model
                .clone()
                .unwrap_or_else(|| arguments.runner.default_model().to_owned()),
            runner: arguments.runner,
        }
    }
}

pub fn run_review_task(task: &ReviewTask, repository: &Repository) -> Result<(), GateError> {
    match task {
        ReviewTask::Local(arguments) => run_local_review(repository, &arguments.into()),
    }
}
