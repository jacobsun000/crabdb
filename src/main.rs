use std::io::{self, Write};

fn repl() {
    loop {
        print!("db > ");
        io::stdout().flush().expect("Error flushing stdout");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Error reading input");
        if input.trim().starts_with('.') {
            match MetaCommand::from(input.trim()) {
                MetaCommand::Exit => {
                    return;
                }
                MetaCommand::Unrecognized => {
                    println!("Unrecognized command '{}'", input.trim());
                }
            }
            continue;
        }
        let statement = match Statement::try_from(input.trim()) {
            Ok(statement) => statement,
            Err(message) => {
                println!("{}", message);
                continue;
            }
        };
        statement.execute();
        println!("Executed.");
    }
}

enum MetaCommand {
    Exit,
    Unrecognized,
}

impl From<&str> for MetaCommand {
    fn from(command: &str) -> Self {
        match command {
            ".exit" => MetaCommand::Exit,
            _ => MetaCommand::Unrecognized,
        }
    }
}

enum StatementKind {
    Select,
    Insert,
}

struct Statement {
    kind: StatementKind,
}

impl Statement {
    fn execute(&self) {
        match self.kind {
            StatementKind::Insert => {
                println!("This is where we would do an insert.");
            }
            StatementKind::Select => {
                println!("This is where we would do a select.");
            }
        }
    }
}

impl TryFrom<&str> for Statement {
    type Error = String;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        if input.starts_with("insert") {
            Ok(Self {
                kind: StatementKind::Insert,
            })
        } else if input.starts_with("select") {
            Ok(Self {
                kind: StatementKind::Select,
            })
        } else {
            Err(format!("Unrecognized keyword at start of '{}'.", input))
        }
    }
}

fn main() {
    repl();
}
