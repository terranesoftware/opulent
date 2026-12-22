use std::io;

#[allow(dead_code)]
#[derive(Debug)]
pub(super) enum Error {
    Io(io::Error),
    Toml(toml::de::Error)
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Error::Io(value)
    }
}

impl From<toml::de::Error> for Error {
    fn from(value: toml::de::Error) -> Self {
        Error::Toml(value)
    }
}