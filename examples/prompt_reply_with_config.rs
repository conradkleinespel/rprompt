use rprompt::ConfigBuilder;
use std::io::Cursor;

fn main() {
    println!("=== prompt_reply_with_config(...) with input_reader and output_writer ===");
    let mut input = Cursor::new("Foobar\n");
    let mut output = Cursor::new(Vec::<u8>::new());
    let config = ConfigBuilder::new()
        .input_reader(&mut input)
        .output_writer(&mut output)
        .build();

    match rprompt::prompt_reply_with_config("What's your name? ", config) {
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
