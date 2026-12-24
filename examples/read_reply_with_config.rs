use rprompt::ConfigBuilder;
use std::io::Cursor;

fn main() {
    println!("=== read_reply_with_config(...) with input_data ===");
    let config = ConfigBuilder::new().input_data("Foobar\r\n").build();
    match rprompt::read_reply_with_config(config) {
        Ok(reply) => println!("You entered: '{}'", reply),
        Err(e) => eprintln!("Error: {}", e),
    }

    println!("\n=== read_reply_with_config(...) with input_reader ===");
    let mut input = Cursor::new("Ada\n");
    let config = ConfigBuilder::new().input_reader(&mut input).build();
    match rprompt::read_reply_with_config(config) {
        Ok(reply) => println!("You entered: '{}'", reply),
        Err(e) => eprintln!("Error: {}", e),
    }
}
