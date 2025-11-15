use std::io::{self, Write};

fn repl() {
    let mut table = Table::new();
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
        match statement.execute(&mut table) {
            Ok(()) => println!("Executed."),
            Err(message) => println!("Error: {}", message),
        }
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

const USERNAME_SIZE: usize = 32;
const EMAIL_SIZE: usize = 255;

#[derive(Clone, Copy, Debug)]
struct Row {
    id: u32,
    username: [u8; USERNAME_SIZE],
    email: [u8; EMAIL_SIZE],
}

impl Row {
    fn parse_line(line: &str) -> Result<Self, String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 {
            return Err("expected 3 fields".into());
        }

        let id: u32 = parts[0].parse().map_err(|_| "Invalid id number.")?;
        let username = parts[1].as_bytes();
        let username: [u8; USERNAME_SIZE] = {
            let mut array = [0; USERNAME_SIZE];
            if username.len() > USERNAME_SIZE {
                return Err("String is too long.".into());
            }
            array[..username.len()].copy_from_slice(username);
            array
        };
        let email = parts[2].as_bytes();
        let email: [u8; EMAIL_SIZE] = {
            let mut array = [0; EMAIL_SIZE];
            if email.len() > EMAIL_SIZE {
                return Err("String is too long.".into());
            }
            array[..email.len()].copy_from_slice(email);
            array
        };

        Ok(Self {
            id,
            username,
            email,
        })
    }
}

const PAGE_SIZE: usize = 4096;
const TABLE_MAX_PAGES: usize = 100;

const ROW_SIZE: usize = std::mem::size_of::<Row>();
const ROWS_PER_PAGE: usize = PAGE_SIZE / ROW_SIZE;
const TABLE_MAX_ROWS: usize = ROWS_PER_PAGE * TABLE_MAX_PAGES;

type Page = [u8; PAGE_SIZE];

pub struct Table {
    pub num_rows: u32,
    pub pages: [Option<Box<Page>>; TABLE_MAX_PAGES],
}

impl Table {
    fn new() -> Self {
        Self {
            num_rows: 0,
            pages: std::array::from_fn(|_| None),
        }
    }

    fn get_page(&self, page_num: usize) -> &Page {
        if page_num >= TABLE_MAX_PAGES {
            panic!("Tried to fetch page {} > max {}", page_num, TABLE_MAX_PAGES);
        }

        if self.pages[page_num].is_none() {
            panic!("Tried to fetch uninitialized page {}", page_num);
        }

        self.pages[page_num].as_deref().unwrap()
    }

    fn get_page_mut(&mut self, page_num: usize) -> &mut Page {
        if page_num >= TABLE_MAX_PAGES {
            panic!("Tried to fetch page {} > max {}", page_num, TABLE_MAX_PAGES);
        }

        if self.pages[page_num].is_none() {
            self.pages[page_num] = Some(Box::new([0u8; PAGE_SIZE]));
        }

        self.pages[page_num].as_deref_mut().unwrap()
    }

    fn row_slot(&self, row_num: u32) -> &[u8] {
        let row_num = row_num as usize;
        if row_num >= TABLE_MAX_ROWS {
            panic!("Row {} out of bounds (max {})", row_num, TABLE_MAX_ROWS);
        }

        let page_num = row_num / ROWS_PER_PAGE;
        let row_offset = row_num % ROWS_PER_PAGE;

        let page = self.get_page(page_num);
        let byte_offset = row_offset * ROW_SIZE;

        &page[byte_offset..byte_offset + ROW_SIZE]
    }

    fn row_slot_mut(&mut self, row_num: u32) -> &mut [u8] {
        let row_num = row_num as usize;
        if row_num >= TABLE_MAX_ROWS {
            panic!("Row {} out of bounds (max {})", row_num, TABLE_MAX_ROWS);
        }

        let page_num = row_num / ROWS_PER_PAGE;
        let row_offset = row_num % ROWS_PER_PAGE;

        let page = self.get_page_mut(page_num);
        let byte_offset = row_offset * ROW_SIZE;

        &mut page[byte_offset..byte_offset + ROW_SIZE]
    }
}

struct Statement {
    kind: StatementKind,
    row: Option<Row>,
}

impl Statement {
    fn execute(&self, table: &mut Table) -> Result<(), String> {
        match self.kind {
            StatementKind::Insert => self.execute_insert(table),
            StatementKind::Select => self.execute_select(table),
        }
    }

    fn execute_insert(&self, table: &mut Table) -> Result<(), String> {
        if let Some(row) = self.row {
            if table.num_rows >= TABLE_MAX_ROWS as u32 {
                return Err("Table full.".into());
            }

            let slot = table.row_slot_mut(table.num_rows);
            let row_bytes: &[u8; ROW_SIZE] = unsafe { std::mem::transmute(&row) };
            slot.copy_from_slice(row_bytes);

            table.num_rows += 1;
            return Ok(());
        }
        Err("No row to insert.".into())
    }

    fn execute_select(&self, table: &Table) -> Result<(), String> {
        for i in 0..table.num_rows {
            let slot = table.row_slot(i);
            let row: &Row = unsafe { &*(slot.as_ptr() as *const Row) };
            println!(
                "({}, {}, {})",
                row.id,
                String::from_utf8_lossy(&row.username).trim_end_matches('\0'),
                String::from_utf8_lossy(&row.email).trim_end_matches('\0')
            );
        }
        Ok(())
    }
}

impl TryFrom<&str> for Statement {
    type Error = String;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        if input.starts_with("insert") {
            let row = input.strip_prefix("insert").ok_or("Missing insert data.")?;
            let row = Row::parse_line(row)?;
            Ok(Self {
                kind: StatementKind::Insert,
                row: Some(row),
            })
        } else if input.starts_with("select") {
            Ok(Self {
                kind: StatementKind::Select,
                row: None,
            })
        } else {
            Err(format!("Unrecognized keyword at start of '{}'.", input))
        }
    }
}

fn main() {
    repl();
}
