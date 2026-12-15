use crate::hygiene::normalize::matching_key;

const SINGLE_WORD_RUN: usize = 4;
const PHRASE_RUN: usize = 3;
const LONGEST_PHRASE: usize = 8;
const PASSES: usize = 4;

pub fn collapse_repeats(text: &str) -> String {
    let mut tokens: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
    let mut collapsed_anything = false;

    for _ in 0..PASSES {
        let (next, collapsed) = collapse_once(&tokens);
        if !collapsed {
            break;
        }
        tokens = next;
        collapsed_anything = true;
    }

    if collapsed_anything {
        tokens.join(" ")
    } else {
        text.to_owned()
    }
}

fn collapse_once(tokens: &[String]) -> (Vec<String>, bool) {
    let keys: Vec<String> = tokens
        .iter()
        .map(|t| {
            let key = matching_key(t);
            if key.is_empty() { t.clone() } else { key }
        })
        .collect();
    let mut result = Vec::with_capacity(tokens.len());
    let mut index = 0;
    let mut collapsed = false;

    while index < tokens.len() {
        let mut matched = None;
        let longest = LONGEST_PHRASE.min((tokens.len() - index) / 2);
        for length in 1..=longest {
            let mut runs = 1;
            while index + (runs + 1) * length <= tokens.len()
                && keys[index..index + length]
                    == keys[index + runs * length..index + (runs + 1) * length]
            {
                runs += 1;
            }
            let trigger = if length == 1 {
                SINGLE_WORD_RUN
            } else {
                PHRASE_RUN
            };
            if runs >= trigger {
                matched = Some((length, runs));
                break;
            }
        }

        match matched {
            Some((length, runs)) => {
                result.extend_from_slice(&tokens[index..index + length]);
                index += runs * length;
                collapsed = true;
            }
            None => {
                result.push(tokens[index].clone());
                index += 1;
            }
        }
    }
    (result, collapsed)
}
