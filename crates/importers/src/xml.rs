//! Small helpers for the XML files stores and DATs use.

/// The text of an entity or character reference, without its `&` and `;`:
/// `amp`, `#8482`, `#x2122`. Unknown entities give an empty string.
pub fn resolve_reference(reference: &str) -> String {
    match reference {
        "amp" => "&".to_owned(),
        "lt" => "<".to_owned(),
        "gt" => ">".to_owned(),
        "quot" => "\"".to_owned(),
        "apos" => "'".to_owned(),
        _ => {
            let code = reference
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| {
                    reference
                        .strip_prefix('#')
                        .and_then(|decimal| decimal.parse().ok())
                });
            code.and_then(char::from_u32)
                .map(String::from)
                .unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_entities_and_character_references() {
        assert_eq!(resolve_reference("amp"), "&");
        assert_eq!(resolve_reference("#8482"), "\u{2122}");
        assert_eq!(resolve_reference("#x2122"), "\u{2122}");
        assert_eq!(resolve_reference("nbsp"), "");
    }
}
