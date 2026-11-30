use crate::BackyardName;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ownership {
    CreatedByBackyards,
    Foreign,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingBackyard {
    pub name: BackyardName,
    pub ownership: Ownership,
    pub is_hidden: bool,
    pub has_own_primary_group: bool,
    pub is_in_staff_group: bool,
    pub shell: String,
}
