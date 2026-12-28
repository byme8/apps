const MARK: char = '@';
const QUOTE: char = '"';

pub fn write(path: &str) -> String {
    if path.contains(char::is_whitespace) {
        format!("{MARK}{QUOTE}{path}{QUOTE}")
    } else {
        format!("{MARK}{path}")
    }
}
