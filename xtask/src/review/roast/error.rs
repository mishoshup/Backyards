use crate::report::GateError;
use crate::review::error::ReviewError;

impl From<RoastError> for GateError {
    fn from(error: RoastError) -> Self {
        ReviewError::from(error).into()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RoastError {
    #[error("roast reports version {actual}; this repository pins {expected}")]
    VersionMismatch { expected: String, actual: String },
    #[error("could not download pinned roast prompt {path}: {reason}")]
    PromptDownload { path: String, reason: String },
    #[error("pinned roast prompt {path} changed: expected digest {expected}, got {actual}")]
    PromptDigestMismatch {
        path: String,
        expected: String,
        actual: String,
    },
    #[error("roast prompt cache is unavailable: {reason}")]
    CacheUnavailable { reason: String },
    #[error("rule {identifier} contains template syntax, which roast would evaluate")]
    TemplateSyntaxInRule { identifier: String },
    #[error(
        "rule {identifier} contains the rules block delimiter, which would end the rules early"
    )]
    BlockDelimiterInRule { identifier: String },
    #[error("roast output is not valid review JSON: {reason}")]
    OutputInvalid { reason: String },
    #[error("roast review finished incomplete: {reason}")]
    Incomplete { reason: String },
    #[error("the roast runner reviews the whole diff and cannot run a single reviewer mode")]
    WholeDiffRunner,
}
