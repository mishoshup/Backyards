use backyard::BackyardAction;
use backyard::BackyardName;
use backyard::BackyardNameError;
use backyard::BackyardSpecification;
use backyard::BackyardsSection;
use backyard::ExistingBackyard;
use backyard::Mismatch;
use backyard::Ownership;
use backyard::plan_backyards;

const EXAMPLE: &str = include_str!("../../../manifests/example.backyards.json");

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn parse_specification(text: &str) -> Result<BackyardSpecification, serde_json::Error> {
    serde_json::from_str(text)
}

fn parse_section(text: &str) -> Result<BackyardsSection, serde_json::Error> {
    serde_json::from_str(text)
}

fn name(text: &str) -> Result<BackyardName, BackyardNameError> {
    BackyardName::new(text)
}

fn existing(text: &str) -> Result<ExistingBackyard, BackyardNameError> {
    Ok(ExistingBackyard {
        name: name(text)?,
        ownership: Ownership::CreatedByBackyards,
        is_hidden: true,
        has_own_primary_group: true,
        is_in_staff_group: false,
        shell: "/bin/zsh".to_owned(),
    })
}

#[test]
fn reads_the_example_manifest_section() -> TestResult {
    let document: serde_json::Value = serde_json::from_str(EXAMPLE)?;
    let section: BackyardsSection =
        serde_json::from_value(document[BackyardsSection::NAME].clone())?;
    assert_eq!(section.backyards().len(), 1);
    assert_eq!(section.backyards()[0].name().as_str(), "yard");
    Ok(())
}

#[test]
fn shell_defaults_to_zsh() -> TestResult {
    assert_eq!(
        parse_specification(r#"{"name":"yard"}"#)?.shell(),
        "/bin/zsh"
    );
    Ok(())
}

#[test]
fn reads_a_declared_shell() -> TestResult {
    let specification = parse_specification(r#"{"name":"yard","shell":"/bin/bash"}"#)?;
    assert_eq!(specification.shell(), "/bin/bash");
    Ok(())
}

#[test]
fn rejects_unknown_fields() {
    assert!(parse_specification(r#"{"name":"yard","extra":1}"#).is_err());
}

#[test]
fn rejects_a_relative_shell() {
    let message = parse_specification(r#"{"name":"yard","shell":"zsh"}"#)
        .err()
        .map(|error| error.to_string());
    assert!(message.is_some_and(|text| text.contains("absolute path")));
}

#[test]
fn rejects_an_empty_or_too_long_name() {
    assert_eq!(BackyardName::new(""), Err(BackyardNameError::Empty));
    assert!(matches!(
        BackyardName::new("a".repeat(32)),
        Err(BackyardNameError::TooLong { .. })
    ));
}

#[test]
fn reports_the_length_in_characters_not_bytes() {
    assert_eq!(
        BackyardName::new("é".repeat(32)),
        Err(BackyardNameError::TooLong {
            length: 32,
            maximum: 31
        })
    );
}

#[test]
fn rejects_a_name_not_starting_with_a_letter() {
    for rejected in ["1yard", "-yard"] {
        assert_eq!(
            BackyardName::new(rejected),
            Err(BackyardNameError::MustStartWithLetter)
        );
    }
}

#[test]
fn rejects_characters_outside_lowercase_digits_and_hyphen() {
    for (rejected, character) in [("Yard", 'Y'), ("ya_rd", '_'), ("ya.rd", '.')] {
        assert_eq!(
            BackyardName::new(rejected),
            Err(BackyardNameError::InvalidCharacter { character })
        );
    }
}

#[test]
fn accepts_names_that_mkuser_accepts() -> TestResult {
    for accepted in ["yard", "client-a", "a1", &"a".repeat(31)] {
        name(accepted)?;
    }
    Ok(())
}

#[test]
fn reads_several_backyards() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"},{"name":"client-a","shell":"/bin/bash"}]"#)?;
    assert_eq!(section.backyards().len(), 2);
    assert_eq!(
        section
            .find(&name("client-a")?)
            .map(BackyardSpecification::shell),
        Some("/bin/bash")
    );
    assert!(section.find(&name("other")?).is_none());
    Ok(())
}

#[test]
fn rejects_duplicate_backyard_names() {
    let message = parse_section(r#"[{"name":"yard"},{"name":"yard"}]"#)
        .err()
        .map(|error| error.to_string());
    assert!(message.is_some_and(|text| text.contains("more than once")));
}

#[test]
fn creates_a_missing_backyard() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"}]"#)?;
    let actions = plan_backyards(&section, &[]);
    assert_eq!(
        actions,
        vec![BackyardAction::Create(section.backyards()[0].clone())]
    );
    Ok(())
}

#[test]
fn keeps_a_matching_backyard() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"}]"#)?;
    let actions = plan_backyards(&section, &[existing("yard")?]);
    assert_eq!(actions, vec![BackyardAction::Keep(name("yard")?)]);
    Ok(())
}

#[test]
fn fixes_staff_group_membership() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"}]"#)?;
    let leaking = ExistingBackyard {
        is_in_staff_group: true,
        ..existing("yard")?
    };
    assert_eq!(
        plan_backyards(&section, &[leaking]),
        vec![BackyardAction::Fix {
            name: name("yard")?,
            mismatches: vec![Mismatch::InStaffGroup],
        }]
    );
    Ok(())
}

#[test]
fn lists_every_mismatch_in_a_stable_order() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"}]"#)?;
    let drifted = ExistingBackyard {
        is_hidden: false,
        has_own_primary_group: false,
        is_in_staff_group: true,
        shell: "/bin/bash".to_owned(),
        ..existing("yard")?
    };
    assert_eq!(
        plan_backyards(&section, &[drifted]),
        vec![BackyardAction::Fix {
            name: name("yard")?,
            mismatches: vec![
                Mismatch::NotHidden,
                Mismatch::NoOwnPrimaryGroup,
                Mismatch::InStaffGroup,
                Mismatch::WrongShell {
                    expected: "/bin/zsh".to_owned(),
                    actual: "/bin/bash".to_owned(),
                },
            ],
        }]
    );
    Ok(())
}

#[test]
fn never_fixes_a_user_that_backyards_did_not_create() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"}]"#)?;
    let foreign = ExistingBackyard {
        ownership: Ownership::Foreign,
        is_in_staff_group: true,
        ..existing("yard")?
    };
    assert_eq!(
        plan_backyards(&section, &[foreign]),
        vec![BackyardAction::Conflict(name("yard")?)]
    );
    Ok(())
}

#[test]
fn reports_owned_backyards_missing_from_the_manifest() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"}]"#)?;
    let foreign_unrelated = ExistingBackyard {
        ownership: Ownership::Foreign,
        ..existing("stranger")?
    };
    let actions = plan_backyards(
        &section,
        &[
            existing("zeta")?,
            existing("yard")?,
            existing("alpha")?,
            foreign_unrelated,
        ],
    );
    assert_eq!(
        actions,
        vec![
            BackyardAction::Keep(name("yard")?),
            BackyardAction::Undeclared(name("alpha")?),
            BackyardAction::Undeclared(name("zeta")?),
        ]
    );
    Ok(())
}

#[test]
fn plans_each_declared_backyard_in_manifest_order() -> TestResult {
    let section = parse_section(r#"[{"name":"yard"},{"name":"client-a"}]"#)?;
    let actions = plan_backyards(&section, &[existing("client-a")?]);
    assert_eq!(
        actions,
        vec![
            BackyardAction::Create(section.backyards()[0].clone()),
            BackyardAction::Keep(name("client-a")?),
        ]
    );
    Ok(())
}
