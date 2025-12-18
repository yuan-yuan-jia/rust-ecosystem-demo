use anyhow::Context;
use ecosystem::MyError;
use std::{fs, mem,num};

fn main() -> Result<(), anyhow::Error> {


    println!("size of anyhow::Error is {}", mem::size_of::<anyhow::Error>());
    println!("size of std::io::Error is {}", mem::size_of::<std::io::Error>());
    println!(
        "size of std::num::ParseIntError is {}",
        size_of::<num::ParseIntError>()
    );
    println!(
        "size of serde_json::Error is {}",
        size_of::<serde_json::Error>()
    );
    println!("size of string is {}", size_of::<String>());
    println!("size of MyError is {}", size_of::<MyError>());

    let filename = "non-existent-file.txt";
    // 使用anyhow.context, 当错误发生时，调用with_context的闭包函数
    let _fd =
        fs::File::open(filename).with_context(|| format!("Can not find file: {}", filename))?;

    fail_with_error()?;
    Ok(())
}

fn fail_with_error() -> Result<(), MyError> {
    Err(MyError::Custom("This is a custom error".to_string()))
}
