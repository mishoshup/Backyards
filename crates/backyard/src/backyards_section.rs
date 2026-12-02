use std::collections::HashSet;

use serde::Deserialize;

use crate::BackyardName;
use crate::BackyardSpecification;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Vec<BackyardSpecification>")]
pub struct BackyardsSection {
    backyards: Vec<BackyardSpecification>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackyardsSectionError {
    #[error("backyard {name} is declared more than once")]
    DuplicateName { name: BackyardName },
}

impl BackyardsSection {
    pub const NAME: &'static str = "backyards";

    #[must_use]
    pub fn backyards(&self) -> &[BackyardSpecification] {
        &self.backyards
    }

    #[must_use]
    pub fn find(&self, name: &BackyardName) -> Option<&BackyardSpecification> {
        self.backyards
            .iter()
            .find(|backyard| backyard.name() == name)
    }
}

impl TryFrom<Vec<BackyardSpecification>> for BackyardsSection {
    type Error = BackyardsSectionError;

    fn try_from(backyards: Vec<BackyardSpecification>) -> Result<Self, Self::Error> {
        validate_names_are_unique(&backyards)?;
        Ok(Self { backyards })
    }
}

fn validate_names_are_unique(
    backyards: &[BackyardSpecification],
) -> Result<(), BackyardsSectionError> {
    let mut seen = HashSet::new();
    backyards
        .iter()
        .map(BackyardSpecification::name)
        .find(|name| !seen.insert(*name))
        .map_or(Ok(()), |name| {
            Err(BackyardsSectionError::DuplicateName { name: name.clone() })
        })
}
