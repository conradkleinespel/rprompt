use rprompt::ConfigBuilder;

fn main() {
    println!("=== prompt_reply_with_config(...) with no output ===");
    println!("Note: No prompt will be shown, since the output is discarded.");
    println!("Just type your reply and press Enter.");
    let config = ConfigBuilder::new().output_discard().build();
    match rprompt::prompt_reply_with_config("What's your name? ", config) {
        Ok(reply) => println!("You entered: '{}'", reply),
        Err(e) => eprintln!("Error: {}", e),
    }
}
