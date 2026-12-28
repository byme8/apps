#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmallFailure {
    TimeOut,
    Refused,
    Limit,
    SignIn,
    Other(String),
}

impl SmallFailure {
    pub fn of(code: &str, message: String) -> Self {
        match code {
            "timeOut" => Self::TimeOut,
            "refused" => Self::Refused,
            "limit" => Self::Limit,
            "signIn" => Self::SignIn,
            _ => Self::Other(message),
        }
    }
}
