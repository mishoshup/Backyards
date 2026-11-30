use serde::Deserialize;

use crate::BackyardName;

const DEFAULT_SHELL: &str = "/bin/zsh";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawBackyardSpecification")]
pub struct BackyardSpecification {
    name: BackyardName,
    shell: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBackyardSpecification {
    name: BackyardName,
    #[serde(default = "default_shell")]
    shell: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackyardSpecificationError {
    #[error("shell {shell:?} must be an absolute path")]
    ShellNotAbsolute { shell: String },
}

impl BackyardSpecification {
    #[must_use]
    pub const fn name(&self) -> &BackyardName {
        &self.name
    }

    #[must_use]
    pub const fn shell(&self) -> &str {
        self.shell.as_str()
    }
}

impl TryFrom<RawBackyardSpecification> for BackyardSpecification {
    type Error = BackyardSpecificationError;

    fn try_from(raw: RawBackyardSpecification) -> Result<Self, Self::Error> {
        validate_shell_is_absolute(&raw.shell)?;
        Ok(Self {
            name: raw.name,
            shell: raw.shell,
        })
    }
}

fn default_shell() -> String {
    DEFAULT_SHELL.to_owned()
}

fn validate_shell_is_absolute(shell: &str) -> Result<(), BackyardSpecificationError> {
    if shell.starts_with('/') {
        return Ok(());
    }
    Err(BackyardSpecificationError::ShellNotAbsolute {
        shell: shell.to_owned(),
    })
}
