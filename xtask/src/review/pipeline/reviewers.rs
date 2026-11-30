use crate::report::GateError;
use crate::review::diff::{AddedLines, parse_added_lines};
use crate::review::prompt::{RuleFile, load_rule_files};
use crate::workspace::Repository;

#[derive(Debug)]
pub struct ReviewContext<'context> {
    pub repository: &'context Repository,
    pub diff: String,
    pub added: AddedLines,
    pub rules: Vec<RuleFile>,
}

pub fn load_review_context(
    repository: &Repository,
    diff: String,
) -> Result<ReviewContext<'_>, GateError> {
    let added = parse_added_lines(&diff)?;
    let rules = load_rule_files(repository)?;
    Ok(ReviewContext {
        repository,
        diff,
        added,
        rules,
    })
}
