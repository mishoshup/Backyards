use std::path::Path;
use std::process::Command;
use std::process::Output;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXAMPLE: &str = "../../manifests/example.backyards.json";

fn run_validate(arguments: &[&str]) -> Result<Output, std::io::Error> {
    Command::new(env!("CARGO_BIN_EXE_backyards"))
        .arg("validate")
        .args(arguments)
        .env("NO_COLOR", "1")
        .output()
}

fn write_manifest(name: &str, text: &str) -> Result<std::path::PathBuf, std::io::Error> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, text)?;
    Ok(path)
}

#[test]
fn valid_manifest_exits_zero() -> TestResult {
    let output = run_validate(&[EXAMPLE])?;
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8(output.stderr)?.starts_with("valid "));
    Ok(())
}

#[test]
fn invalid_garden_name_exits_one_with_the_reason() -> TestResult {
    let path = write_manifest(
        "bad-garden.json",
        r#"{"schema_version":1,"gardens":[{"name":"Bad","image":"alpine"}]}"#,
    )?;
    let output = run_validate(&[path.to_str().ok_or("path is not utf-8")?])?;
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.contains("error: section gardens is invalid"));
    assert!(stderr.contains("hint: "));
    Ok(())
}

#[test]
fn json_output_lists_every_problem_on_standard_output() -> TestResult {
    let path = write_manifest(
        "unknown-section.json",
        r#"{"schema_version":1,"machines":[]}"#,
    )?;
    let output = run_validate(&["--json", path.to_str().ok_or("path is not utf-8")?])?;
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["valid"], false);
    assert_eq!(report["problems"][0], "section machines is not known");
    Ok(())
}

#[test]
fn missing_file_exits_one() -> TestResult {
    let output = run_validate(&["does-not-exist.json"])?;
    assert_eq!(output.status.code(), Some(1));
    Ok(())
}

#[test]
fn missing_argument_is_a_usage_error() -> TestResult {
    let output = run_validate(&[])?;
    assert_eq!(output.status.code(), Some(2));
    Ok(())
}
