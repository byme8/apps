use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    Key(String),
    KeyLost,
    PortTaken(u16),
    Port(String),
    Start(String),
    NoAddress,
    Link,
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Key(why) => write!(
                f,
                "The key of this Mac could not be read, so nothing is shared: {why}."
            ),
            Self::KeyLost => f.write_str(
                "The key of this Mac is not the one your devices know, so nothing is shared. \
                 Unpair them, then pair them again.",
            ),
            Self::PortTaken(port) => write!(
                f,
                "Port {port} is used by another program, so nothing is shared. \
                 With another port, your devices must be paired again."
            ),
            Self::Port(why) | Self::Start(why) => {
                write!(f, "Sharing could not start: {why}.")
            }
            Self::NoAddress => {
                f.write_str("This Mac is in no local network, so no device can reach it.")
            }
            Self::Link => f.write_str("No pairing link could be made."),
        }
    }
}
