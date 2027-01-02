const RISKS: [(&str, &str); 5] = [
    ("push", "Pushes"),
    ("deploy", "Deploys"),
    ("releas", "Releases"),
    ("delet", "Deletes"),
    ("commit", "Commits"),
];

pub fn risk_in(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
    let mut risks = RISKS.iter();
    let found = risks.find(|(stem, _)| words.iter().any(|word| word.starts_with(stem)));
    found.map(|(_, told)| *told)
}
