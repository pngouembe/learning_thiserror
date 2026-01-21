use std::path::{Path, PathBuf};

use thiserror::Error;

pub type Result<T> = std::result::Result<T, MyError>;

#[derive(Debug, Error)]
pub enum MyError {
    #[error("Nothing to do with this error")]
    Nothing,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    ContextualizedError(#[from] ContextualizedError),
}

#[derive(Debug, Error)]
#[error("{context}\n\t↳{source}")]
pub struct ContextualizedError {
    pub source: Box<MyError>,
    pub context: ErrorKind,
}

#[derive(Debug, Error)]
pub enum ErrorKind {
    #[error("Failed to write to file \"{}\"", .0.display())]
    IoWrite(PathBuf),
    #[error("{0}")]
    Custom(String),
}

impl<T: Into<String>> From<T> for ErrorKind {
    fn from(value: T) -> Self {
        Self::Custom(value.into())
    }
}

pub trait Context<T, C> {
    fn context(self, context: C) -> std::result::Result<T, MyError>;
}

impl<T, E: Into<MyError>, C: Into<ErrorKind>> Context<T, C> for std::result::Result<T, E> {
    fn context(self, context: C) -> std::result::Result<T, MyError> {
        self.map_err(|err| {
            MyError::ContextualizedError(ContextualizedError {
                source: Box::new(err.into()),
                context: context.into(),
            })
        })
    }
}
