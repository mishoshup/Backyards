mod validate;

use crate::cli::Command;
use crate::exit_status::ExitStatus;
use crate::printer::Printer;

pub(crate) fn run_command(command: &Command, printer: Printer) -> ExitStatus {
    match command {
        Command::Validate(arguments) => validate::run_validate(arguments, printer),
    }
}
