mod cli;
mod command;
mod exit_status;
mod printer;

use std::process::ExitCode;

use clap::Parser as _;

use crate::cli::Cli;
use crate::exit_status::ExitStatus;
use crate::printer::Printer;

fn main() -> ExitCode {
    match Cli::try_parse() {
        Ok(cli) => run(&cli),
        Err(error) => report_usage_problem(&error),
    }
}

fn run(cli: &Cli) -> ExitCode {
    let printer = Printer::detect(cli.json);
    command::run_command(&cli.command, printer).into()
}

fn report_usage_problem(error: &clap::Error) -> ExitCode {
    if error.print().is_err() {
        return ExitStatus::Failure.into();
    }
    ExitStatus::from_usage_problem(error).into()
}
