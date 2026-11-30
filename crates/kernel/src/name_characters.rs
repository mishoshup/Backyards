#[must_use]
pub fn find_disallowed_character(candidate: &str) -> Option<char> {
    candidate
        .chars()
        .find(|character| !is_allowed_character(*character))
}

const fn is_allowed_character(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}
