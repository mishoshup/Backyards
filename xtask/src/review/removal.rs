use std::path::Path;

use crate::report::GateError;
use crate::report::write_report_line;

pub(crate) fn keep_output_unless_removal_failed<Output>(
    description: &str,
    output: Result<Output, GateError>,
    removal: Result<(), GateError>,
) -> Result<Output, GateError> {
    match (output, removal) {
        (Ok(value), Ok(())) => Ok(value),
        (Ok(_), Err(removal_failure)) => {
            write_report_line(&format!(
                "{description} was discarded because removal failed"
            ))?;
            Err(removal_failure)
        }
        (Err(run_failure), Ok(())) => Err(run_failure),
        (Err(run_failure), Err(removal_failure)) => {
            write_report_line(&removal_failure.to_string())?;
            Err(run_failure)
        }
    }
}

pub(crate) fn report_removal_result(path: &Path, result: std::io::Result<()>) {
    if let Err(failure) = result {
        drop(write_report_line(&format!(
            "could not remove {}: {failure}",
            path.display()
        )));
    }
}
