use serde::Deserialize;
use serde::Deserializer;

use crate::review::model::Confidence;
use crate::review::model::Violation;
use crate::review::roast::error::RoastError;

const HIGH_CONFIDENCE_FLOOR: f64 = 0.8;
pub(crate) const UNSPECIFIED_RULE_IDENTIFIER: &str = "UNSPECIFIED";
const RULE_PREFIX_OPENING: char = '[';
const RULE_PREFIX_CLOSING: char = ']';

#[derive(Debug, Deserialize)]
struct RoastReport {
    #[serde(deserialize_with = "treat_null_as_default")]
    findings: Vec<RoastFinding>,
    #[serde(default, rename = "incomplete")]
    is_incomplete: bool,
    #[serde(default, deserialize_with = "treat_null_as_default")]
    stop_reason: String,
}

#[derive(Debug, Deserialize)]
struct RoastFinding {
    confidence: f64,
    description: String,
    file: String,
    #[serde(default, deserialize_with = "treat_null_as_default")]
    lines: Vec<u32>,
    #[serde(default, deserialize_with = "treat_null_as_default")]
    fixed_code: String,
}

fn treat_null_as_default<'de, Source, Value>(source: Source) -> Result<Value, Source::Error>
where
    Source: Deserializer<'de>,
    Value: Deserialize<'de> + Default,
{
    Ok(Option::<Value>::deserialize(source)?.unwrap_or_default())
}

pub fn parse_roast_violations(output: &str) -> Result<Vec<Violation>, RoastError> {
    let report = parse_report(output)?;
    reject_incomplete(&report)?;
    Ok(report.findings.into_iter().map(Violation::from).collect())
}

fn parse_report(output: &str) -> Result<RoastReport, RoastError> {
    serde_json::from_str(output.trim()).map_err(|source| RoastError::OutputInvalid {
        reason: source.to_string(),
    })
}

fn reject_incomplete(report: &RoastReport) -> Result<(), RoastError> {
    if !report.is_incomplete {
        return Ok(());
    }
    Err(RoastError::Incomplete {
        reason: describe_stop_reason(&report.stop_reason),
    })
}

fn describe_stop_reason(stop_reason: &str) -> String {
    if stop_reason.is_empty() {
        return "no stop reason was reported".to_owned();
    }
    stop_reason.to_owned()
}

impl From<RoastFinding> for Violation {
    fn from(finding: RoastFinding) -> Self {
        let (rule_identifier, description) = split_rule_prefix(&finding.description);
        Self {
            rule_identifier,
            path: finding.file,
            line: finding.lines.iter().copied().min().unwrap_or(0),
            body: append_suggested_fix(&description, &finding.fixed_code),
            confidence: classify_confidence(finding.confidence),
        }
    }
}

fn split_rule_prefix(description: &str) -> (String, String) {
    let trimmed = description.trim();
    match read_bracketed_prefix(trimmed) {
        Some((identifier, remainder)) => (identifier.to_owned(), remainder.trim().to_owned()),
        None => (UNSPECIFIED_RULE_IDENTIFIER.to_owned(), trimmed.to_owned()),
    }
}

fn read_bracketed_prefix(text: &str) -> Option<(&str, &str)> {
    let inside = text.strip_prefix(RULE_PREFIX_OPENING)?;
    let (identifier, remainder) = inside.split_once(RULE_PREFIX_CLOSING)?;
    Some((identifier.trim(), remainder))
}

fn append_suggested_fix(description: &str, fixed_code: &str) -> String {
    if fixed_code.trim().is_empty() {
        return description.to_owned();
    }
    format!(
        "{description}\n\nSuggested fix:\n```\n{}\n```",
        fixed_code.trim()
    )
}

fn classify_confidence(confidence: f64) -> Confidence {
    if confidence >= HIGH_CONFIDENCE_FLOOR {
        Confidence::High
    } else {
        Confidence::Low
    }
}
