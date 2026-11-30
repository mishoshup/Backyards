use serde::{Deserialize, Serialize};

const MAXIMUM_LENGTH: usize = 31;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BackyardName(String);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackyardNameError {
    #[error("backyard name is empty")]
    Empty,
    #[error("backyard name has {length} characters, the maximum is {maximum}")]
    TooLong { length: usize, maximum: usize },
    #[error(
        "backyard name contains {character:?}, only lowercase letters, digits and hyphens are allowed"
    )]
    InvalidCharacter { character: char },
    #[error("backyard name must start with a lowercase letter")]
    MustStartWithLetter,
}

impl BackyardName {
    pub fn new(candidate: impl Into<String>) -> Result<Self, BackyardNameError> {
        let candidate = candidate.into();
        validate_length(&candidate)?;
        validate_characters(&candidate)?;
        validate_first_character(&candidate)?;
        Ok(Self(candidate))
    }

    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

const fn validate_length(candidate: &str) -> Result<(), BackyardNameError> {
    if candidate.is_empty() {
        return Err(BackyardNameError::Empty);
    }
    if candidate.len() > MAXIMUM_LENGTH {
        return Err(BackyardNameError::TooLong {
            length: candidate.len(),
            maximum: MAXIMUM_LENGTH,
        });
    }
    Ok(())
}

fn validate_characters(candidate: &str) -> Result<(), BackyardNameError> {
    candidate
        .chars()
        .find(|character| !is_allowed_character(*character))
        .map_or(Ok(()), |character| {
            Err(BackyardNameError::InvalidCharacter { character })
        })
}

const fn is_allowed_character(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}

fn validate_first_character(candidate: &str) -> Result<(), BackyardNameError> {
    if candidate.starts_with(|character: char| character.is_ascii_lowercase()) {
        return Ok(());
    }
    Err(BackyardNameError::MustStartWithLetter)
}

impl TryFrom<String> for BackyardName {
    type Error = BackyardNameError;

    fn try_from(candidate: String) -> Result<Self, Self::Error> {
        Self::new(candidate)
    }
}

impl From<BackyardName> for String {
    fn from(name: BackyardName) -> Self {
        name.0
    }
}

impl std::fmt::Display for BackyardName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}
