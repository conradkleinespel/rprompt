use rprompt::read_reply;

fn main() {
    println!("=== read_reply() ===");
    match read_reply() {
        Ok(reply) => println!("You entered: '{}'", reply),
        Err(e) => eprintln!("Error: {}", e),
    }
}
