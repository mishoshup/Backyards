use crate::report::GateError;
use crate::review::diff::AddedLines;
use crate::review::diff::parse_added_lines;
use crate::review::prompt::RuleFile;
use crate::review::prompt::load_rule_files;
use crate::workspace::Repository;

#[derive(Debug)]
pub(crate) struct ReviewContext {
    pub(crate) diff: String,
    pub(crate) added: AddedLines,
    pub(crate) rules: Vec<RuleFile>,
}

pub(crate) fn load_review_context(
    repository: &Repository,
    diff: String,
) -> Result<ReviewContext, GateError> {
    let added = parse_added_lines(&diff)?;
    let rules = load_rule_files(repository)?;
    Ok(ReviewContext { diff, added, rules })
}
