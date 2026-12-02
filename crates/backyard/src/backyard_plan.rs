use crate::BackyardName;
use crate::BackyardSpecification;
use crate::BackyardsSection;
use crate::ExistingBackyard;
use crate::Ownership;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mismatch {
    NotHidden,
    NoOwnPrimaryGroup,
    InStaffGroup,
    WrongShell { expected: String, actual: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackyardAction {
    Create(BackyardSpecification),
    Keep(BackyardName),
    Fix {
        name: BackyardName,
        mismatches: Vec<Mismatch>,
    },
    Conflict(BackyardName),
    Undeclared(BackyardName),
}

#[must_use]
pub fn plan_backyards(
    section: &BackyardsSection,
    existing: &[ExistingBackyard],
) -> Vec<BackyardAction> {
    let mut actions = plan_declared_backyards(section, existing);
    actions.extend(plan_undeclared_backyards(section, existing));
    actions
}

#[must_use]
pub fn plan_backyard(
    specification: &BackyardSpecification,
    existing: Option<&ExistingBackyard>,
) -> BackyardAction {
    match existing {
        None => BackyardAction::Create(specification.clone()),
        Some(found) if found.ownership == Ownership::Foreign => {
            BackyardAction::Conflict(found.name.clone())
        }
        Some(found) => action_for_owned_backyard(specification, found),
    }
}

fn plan_declared_backyards(
    section: &BackyardsSection,
    existing: &[ExistingBackyard],
) -> Vec<BackyardAction> {
    section
        .backyards()
        .iter()
        .map(|specification| {
            plan_backyard(specification, find_existing(existing, specification.name()))
        })
        .collect()
}

fn plan_undeclared_backyards(
    section: &BackyardsSection,
    existing: &[ExistingBackyard],
) -> Vec<BackyardAction> {
    let mut names: Vec<&BackyardName> = existing
        .iter()
        .filter(|candidate| is_owned_and_undeclared(section, candidate))
        .map(|candidate| &candidate.name)
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| BackyardAction::Undeclared(name.clone()))
        .collect()
}

fn is_owned_and_undeclared(section: &BackyardsSection, candidate: &ExistingBackyard) -> bool {
    candidate.ownership == Ownership::CreatedByBackyards && section.find(&candidate.name).is_none()
}

fn find_existing<'existing>(
    existing: &'existing [ExistingBackyard],
    name: &BackyardName,
) -> Option<&'existing ExistingBackyard> {
    existing.iter().find(|candidate| candidate.name == *name)
}

fn action_for_owned_backyard(
    specification: &BackyardSpecification,
    existing: &ExistingBackyard,
) -> BackyardAction {
    let mismatches = find_mismatches(specification, existing);
    if mismatches.is_empty() {
        return BackyardAction::Keep(specification.name().clone());
    }
    BackyardAction::Fix {
        name: specification.name().clone(),
        mismatches,
    }
}

fn find_mismatches(
    specification: &BackyardSpecification,
    existing: &ExistingBackyard,
) -> Vec<Mismatch> {
    [
        (!existing.is_hidden).then_some(Mismatch::NotHidden),
        (!existing.has_own_primary_group).then_some(Mismatch::NoOwnPrimaryGroup),
        existing.is_in_staff_group.then_some(Mismatch::InStaffGroup),
        shell_mismatch(specification, existing),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn shell_mismatch(
    specification: &BackyardSpecification,
    existing: &ExistingBackyard,
) -> Option<Mismatch> {
    (existing.shell != specification.shell()).then(|| Mismatch::WrongShell {
        expected: specification.shell().to_owned(),
        actual: existing.shell.clone(),
    })
}
