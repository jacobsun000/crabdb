use std::io::{self, Write};

pub fn repl() {
    loop {
        print!("db > ");
        io::stdout().flush().expect("Error flushing stdout");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Error reading input");
        match input.trim() {
            ".exit" => {
                return;
            }
            _ => {
                println!("Unrecognized command '{}'", input.trim());
            }
        }
    }
}
