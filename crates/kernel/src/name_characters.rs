#[derive(Debug, PartialEq, Eq)]
pub enum LengthProblem {
    Empty,
    TooLong { length: usize },
}

pub fn check_length(candidate: &str, maximum: usize) -> Result<(), LengthProblem> {
    if candidate.is_empty() {
        return Err(LengthProblem::Empty);
    }
    let length = candidate.chars().count();
    if length > maximum {
        return Err(LengthProblem::TooLong { length });
    }
    Ok(())
}

#[must_use]
pub fn find_disallowed_character(candidate: &str) -> Option<char> {
    candidate
        .chars()
        .find(|character| !is_allowed_character(*character))
}

const fn is_allowed_character(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}
