#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum RemoteError {
    BadLink(String),
    BadKey,
    BadMac,
    NotStarted(String),
}

impl std::fmt::Display for RemoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadLink(why) => f.write_str(why),
            Self::BadKey => f.write_str("The key of this device cannot be used."),
            Self::BadMac => f.write_str("What is known of the Mac cannot be used."),
            Self::NotStarted(why) => write!(f, "The connection was not started: {why}."),
        }
    }
}

impl std::error::Error for RemoteError {}
