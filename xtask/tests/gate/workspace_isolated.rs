use xtask::report::GateError;
use xtask::workspace::IsolatedCommand;
use xtask::workspace::capture_isolated_command;

const OVER_THE_LIMIT_BYTES: &str = "9000000";

fn environment_with_path() -> Vec<(String, String)> {
    vec![("PATH".to_owned(), "/usr/bin:/bin".to_owned())]
}

#[test]
fn output_over_the_limit_is_rejected() {
    let environment = environment_with_path();
    let result = capture_isolated_command(
        &std::env::temp_dir(),
        &IsolatedCommand {
            program: "head",
            arguments: &["-c", OVER_THE_LIMIT_BYTES, "/dev/zero"],
            accepted_exit_codes: &[0],
            environment: &environment,
        },
    );
    assert!(matches!(result, Err(GateError::OutputTooLarge { .. })));
}

#[test]
fn only_the_given_environment_reaches_the_child() {
    let environment = environment_with_path();
    let capture = capture_isolated_command(
        &std::env::temp_dir(),
        &IsolatedCommand {
            program: "env",
            arguments: &[],
            accepted_exit_codes: &[0],
            environment: &environment,
        },
    )
    .unwrap();
    assert!(capture.stdout.contains("PATH=/usr/bin:/bin"));
    assert!(!capture.stdout.contains("HOME="));
}
