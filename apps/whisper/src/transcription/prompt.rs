pub const PROMPT_TOKEN_BUDGET: usize = 223;

pub const SEPARATOR: &str = ", ";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prompt {
    pub text: Option<String>,
    pub included: Vec<String>,
    pub dropped: Vec<String>,
}

impl Prompt {
    pub fn did_truncate(&self) -> bool {
        !self.dropped.is_empty()
    }
}

pub fn vocabulary_prompt(
    terms: &[String],
    token_budget: usize,
    count_tokens: &dyn Fn(&str) -> usize,
) -> Prompt {
    let budget = token_budget.min(PROMPT_TOKEN_BUDGET);
    let fits = |count: usize| count_tokens(&terms[..count].join(SEPARATOR)) <= budget;
    let included = if terms.is_empty() || budget == 0 {
        0
    } else if fits(terms.len()) {
        terms.len()
    } else {
        let (mut low, mut high) = (0, terms.len() - 1);
        while low < high {
            let middle = (low + high).div_ceil(2);
            if fits(middle) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        low
    };
    Prompt {
        text: (included > 0).then(|| terms[..included].join(SEPARATOR)),
        included: terms[..included].to_vec(),
        dropped: terms[included..].to_vec(),
    }
}
