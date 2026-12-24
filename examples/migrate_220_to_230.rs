//! Migration example for rprompt 2.2 => 2.3: move `*_from_bufread` calls to
//! the `ConfigBuilder` API.
//!
//! The deprecated `*_from_bufread` wrappers remain available in 2.3, but new
//! code should use `ConfigBuilder` with borrowed readers and writers.

use rprompt::{ConfigBuilder, prompt_reply_with_config, read_reply_with_config};
use std::io::Cursor;

/*
// Before (2.2): deprecated *_from_bufread usage (still available in 2.3).
fn old_usage() {
    let mut input = Cursor::new("Foobar\n");
    let reply = rprompt::read_reply_from_bufread(&mut input).unwrap();
    println!("You entered: '{}'", reply);

    let mut input = Cursor::new("Foobar\r\n");
    let mut output = Cursor::new(Vec::<u8>::new());
    let reply = rprompt::prompt_reply_from_bufread(
        &mut input,
        &mut output,
        "What's your name? ",
    )
    .unwrap();
    println!("You entered: '{}'", reply);
}
*/

fn read_reply_from_reader() {
    println!("=== read_reply_with_config(...) with borrowed input_reader ===");
    let mut input = Cursor::new("Foobar\n");
    let config = ConfigBuilder::new()
        .input_reader(&mut input)
        .output_discard()
        .build();

    match read_reply_with_config(config) {
        Ok(reply) => println!("You entered: '{}'", reply),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn prompt_reply_to_writer() {
    println!("\n=== prompt_reply_with_config(...) with borrowed input_reader/output_writer ===");
    let mut input = Cursor::new("Foobar\r\n");
    let mut output = Cursor::new(Vec::<u8>::new());
    let config = ConfigBuilder::new()
        .input_reader(&mut input)
        .output_writer(&mut output)
        .build();

    match prompt_reply_with_config("What's your name? ", config) {
        Ok(reply) => {
            println!("You entered: '{}'", reply);
            println!(
                "Prompt written: '{}'",
                String::from_utf8_lossy(&output.into_inner())
            );
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn main() {
    read_reply_from_reader();
    prompt_reply_to_writer();
}
