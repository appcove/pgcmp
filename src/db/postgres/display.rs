/// Cut `s` to at most `max_chars` characters, appending `...` when anything
/// was cut. Counts characters rather than bytes, so multi-byte text such as
/// `Δ` is never split.
pub fn ellipsize(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((end, _)) => format!("{}...", &s[..end]),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::ellipsize;

    #[test]
    fn short_text_is_unchanged() {
        assert_eq!(ellipsize("abc", 3), "abc");
        assert_eq!(ellipsize("", 3), "");
    }

    #[test]
    fn long_text_is_cut_with_ellipsis() {
        assert_eq!(ellipsize("abcd", 3), "abc...");
    }

    #[test]
    fn multibyte_char_at_cut_is_not_split() {
        // Δ is two bytes; a byte cut at 3 would land inside it
        assert_eq!(ellipsize("abΔΔ", 3), "abΔ...");
        assert_eq!(ellipsize("abΔ", 3), "abΔ");
    }
}
