use std::fmt;

#[derive(Debug)]
pub struct Error {
    msg: String,
    line: Option<String>,
}

impl Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}
