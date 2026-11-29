use regex::Regex;

use crate::review::tools::error::ToolError;

pub fn compile_pattern(pattern: &str) -> Result<Regex, ToolError> {
    Regex::new(pattern).map_err(|source| ToolError::InvalidPattern {
        reason: source.to_string(),
    })
}
