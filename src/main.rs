use learning_thiserror::{Result, hello_world, multi_level_function};

fn main() -> Result<()> {
    let result_1 = hello_world().inspect_err(|e| println!("error 1: {}\n", e));
    let result_2 = multi_level_function().inspect_err(|e| println!("error 2: {}\n", e));

    result_2
}
