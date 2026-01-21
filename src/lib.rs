mod error;

use std::path::Path;

pub use error::{Context, MyError, Result};

use crate::error::ErrorKind;

pub fn hello_world() -> Result<()> {
    println!("hello world");
    let path = Path::new("this_file_is_unwritable.txt");

    std::fs::write(&path, "toto").context(ErrorKind::IoWrite(path.to_path_buf()))?;
    Err(MyError::Nothing)
}

pub fn multi_level_function() -> Result<()> {
    level_1().context("calling this from level_0")
}

fn level_1() -> Result<()> {
    level_2().context("calling this from level_1")?;
    Ok(())
}

fn level_2() -> Result<()> {
    let path = Path::new("this_file_is_unwritable.txt");
    std::fs::write(&path, "toto").context(ErrorKind::IoWrite(path.to_path_buf()))?;
    Ok(())
}
