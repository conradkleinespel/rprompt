use rprompt::prompt_reply;

fn main() {
    println!("=== prompt_reply() ===");
    match prompt_reply("What's your name? ") {
        Ok(reply) => println!("You entered: '{}'", reply),
        Err(e) => eprintln!("Error: {}", e),
    }
}
