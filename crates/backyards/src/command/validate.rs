use std::io;
use std::path::Path;

use backyard::BackyardsSection;
use gardens::GardensSection;
use manifest::Manifest;
use manifest::ManifestReader as _;
use manifest_json::JsonManifestReader;
use serde::Serialize;

use crate::cli::ValidateArguments;
use crate::exit_status::ExitStatus;
use crate::printer::Printer;
use crate::printer::write_data;
use crate::printer::write_diagnostic;

const REPORT_SCHEMA_VERSION: u32 = 1;

#[derive(Serialize)]
struct ValidationReport<'path> {
    schema_version: u32,
    valid: bool,
    path: &'path str,
    problems: &'path [String],
}

pub(super) fn run_validate(arguments: &ValidateArguments, printer: Printer) -> ExitStatus {
    let path = arguments.file.as_path();
    let problems = collect_problems(path);
    if let Err(error) = report_validation(path, &problems, printer) {
        write_diagnostic(&format!("error: cannot write the report: {error}")).ok();
        return ExitStatus::Failure;
    }
    if problems.is_empty() {
        ExitStatus::Success
    } else {
        ExitStatus::Failure
    }
}

fn collect_problems(path: &Path) -> Vec<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => collect_manifest_problems(&text),
        Err(error) => vec![format!("cannot read the manifest: {error}")],
    }
}

fn collect_manifest_problems(text: &str) -> Vec<String> {
    match JsonManifestReader.read(text) {
        Ok(manifest) => collect_section_problems(&manifest),
        Err(error) => vec![error.to_string()],
    }
}

fn collect_section_problems(manifest: &Manifest) -> Vec<String> {
    let mut problems = Vec::new();
    problems.extend(section_problem::<BackyardsSection>(
        manifest,
        BackyardsSection::NAME,
    ));
    problems.extend(section_problem::<GardensSection>(
        manifest,
        GardensSection::NAME,
    ));
    problems.extend(unclaimed_section_problems(manifest));
    problems
}

fn section_problem<Section: serde::de::DeserializeOwned>(
    manifest: &Manifest,
    name: &str,
) -> Option<String> {
    manifest
        .section::<Section>(name)
        .err()
        .map(|error| error.to_string())
}

fn unclaimed_section_problems(manifest: &Manifest) -> Vec<String> {
    manifest
        .unclaimed_sections(&[BackyardsSection::NAME, GardensSection::NAME])
        .into_iter()
        .map(|name| format!("section {name} is not known"))
        .collect()
}

fn report_validation(path: &Path, problems: &[String], printer: Printer) -> io::Result<()> {
    if printer.is_json() {
        report_validation_as_json(path, problems)
    } else {
        report_validation_as_text(path, problems, printer)
    }
}

fn report_validation_as_json(path: &Path, problems: &[String]) -> io::Result<()> {
    let report = ValidationReport {
        schema_version: REPORT_SCHEMA_VERSION,
        valid: problems.is_empty(),
        path: &path.display().to_string(),
        problems,
    };
    let text = serde_json::to_string(&report).map_err(io::Error::other)?;
    write_data(&text)
}

fn report_validation_as_text(path: &Path, problems: &[String], printer: Printer) -> io::Result<()> {
    if problems.is_empty() {
        return printer.write_success("valid", &path.display().to_string());
    }
    for problem in problems {
        printer.write_error(problem)?;
    }
    printer.write_hint("fix the manifest and run backyards validate again")
}
