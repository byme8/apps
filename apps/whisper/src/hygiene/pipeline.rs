use crate::hygiene::normalize::normalize;
use crate::hygiene::phrases::strip_hallucinations;
use crate::hygiene::repeats::collapse_repeats;
use crate::language::Language;

pub fn clean(text: &str, language: Language) -> Option<String> {
    let filtered = strip_hallucinations(text, language);
    let collapsed = collapse_repeats(&filtered);
    let refiltered = if collapsed == filtered {
        filtered
    } else {
        strip_hallucinations(&collapsed, language)
    };
    let normalized = normalize(&refiltered);
    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}
