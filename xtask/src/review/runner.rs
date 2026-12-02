use clap::ValueEnum;

use crate::review::ReviewerMode;

const OPENCODE_DEFAULT_MODEL: &str = "opencode/big-pickle";
const CLAUDE_DEFAULT_MODEL: &str = "sonnet";
const ROAST_DEFAULT_MODEL: &str = "deepseek/deepseek-v4-flash";
const NO_TOOLS: &str = "";
const HOLISTIC_TOOLS: &str = "Read,Grep,Glob";

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ReviewRunner {
    Opencode,
    Claude,
    Roast,
}

impl ReviewRunner {
    #[must_use]
    pub(crate) const fn default_model(self) -> &'static str {
        match self {
            Self::Opencode => OPENCODE_DEFAULT_MODEL,
            Self::Claude => CLAUDE_DEFAULT_MODEL,
            Self::Roast => ROAST_DEFAULT_MODEL,
        }
    }

    #[must_use]
    pub(crate) const fn program(self) -> &'static str {
        match self {
            Self::Opencode => "opencode",
            Self::Claude => "claude",
            Self::Roast => "roast",
        }
    }
}

#[must_use]
pub(crate) const fn claude_tools(mode: ReviewerMode) -> &'static str {
    match mode {
        ReviewerMode::Inline => NO_TOOLS,
        ReviewerMode::Holistic => HOLISTIC_TOOLS,
    }
}
