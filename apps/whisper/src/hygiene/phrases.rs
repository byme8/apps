use std::collections::HashSet;
use std::sync::OnceLock;

use crate::hygiene::normalize::{matching_key, sentence_segments};
use crate::language::Language;

const KNOWN: [&str; 26] = [
    "Дякую за перегляд!",
    "Дякую за перегляд, до нових зустрічей!",
    "Субтитри створені спільнотою",
    "Субтитри створені спільнотою Amara.org",
    "Субтитрування виконано спільнотою Amara.org",
    "Редактор субтитрів А.Семкін",
    "Редактор субтитрів А.Семкін Коректор А.Кулакова",
    "Редактор субтитрів А.Семкін Коректор А.Єгорова",
    "Дякую за увагу!",
    "Спасибо за просмотр!",
    "Спасибо за внимание!",
    "Продолжение следует...",
    "Субтитры сделал DimaTorzok",
    "Субтитры делал DimaTorzok",
    "Субтитры создавал DimaTorzok",
    "Субтитры и перевод сделал DimaTorzok",
    "Редактор субтитров А.Синецкая Корректор А.Егорова",
    "Thanks for watching!",
    "Thank you for watching!",
    "Thanks for watching, and I'll see you in the next video.",
    "I'll see you in the next video.",
    "Please subscribe to my channel",
    "Thanks for watching and don't forget to subscribe",
    "Subtitles by the Amara.org community",
    "Subtitles created by the Amara.org community",
    "Amara.org",
];

const MARKERS: [&str; 1] = ["[BLANK_AUDIO]"];

fn keys() -> &'static HashSet<String> {
    static KEYS: OnceLock<HashSet<String>> = OnceLock::new();
    KEYS.get_or_init(|| {
        KNOWN
            .iter()
            .chain(MARKERS.iter())
            .map(|p| matching_key(p))
            .filter(|k| !k.is_empty())
            .collect()
    })
}

pub fn strip_hallucinations(text: &str, _language: Language) -> String {
    let keys = keys();
    if keys.contains(&matching_key(text)) {
        return String::new();
    }

    let mut segments = sentence_segments(text);
    while let Some(last) = segments.last() {
        let key = matching_key(last);
        if !(key.is_empty() || keys.contains(&key)) {
            break;
        }
        segments.pop();
    }
    segments.concat()
}
