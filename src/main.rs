use std::env;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};

fn repl(db_path: &str) {
    let mut table = Table::new(db_path);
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
                    let result = table.save();
                    if result.is_err() {
                        println!("Error saving database: {}", result.err().unwrap());
                    }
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

pub struct Pager {
    pub file: File,
    pub file_length: usize,
    pub pages: [Option<Box<Page>>; TABLE_MAX_PAGES],
}

impl Pager {
    pub fn open(db_path: &str) -> io::Result<Self> {
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(db_path)?;

        let file_length = file.metadata()?.len() as usize;

        Ok(Self {
            file,
            file_length,
            pages: std::array::from_fn(|_| None),
        })
    }

    pub fn get(&mut self, page_num: usize) -> Result<&mut Page, String> {
        if page_num >= TABLE_MAX_PAGES {
            panic!("Tried to fetch page {} > max {}", page_num, TABLE_MAX_PAGES);
        }
        if self.pages[page_num].is_some() {
            return Ok(self.pages[page_num]
                .as_deref_mut()
                .ok_or("Failed to get page.")?);
        }

        let mut page = Box::new([0u8; PAGE_SIZE]);

        let num_pages = self.file_length.div_ceil(PAGE_SIZE);

        if page_num < num_pages {
            let page_pos = (page_num * PAGE_SIZE) as u64;
            self.file
                .seek(SeekFrom::Start(page_pos))
                .map_err(|_| "Error seeking file.".to_string())?;
            self.file
                .read(&mut page[..])
                .map_err(|_| "Error seeking file".to_string())?;
        }
        self.pages[page_num] = Some(page);
        self.pages[page_num]
            .as_deref_mut()
            .ok_or("Failed to get page.".into())
    }

    pub fn flush(&mut self, page_num: usize, size: usize) -> Result<(), String> {
        if self.pages[page_num].is_none() {
            return Err("Tried to flush null page.".into());
        }

        let page_pos = (page_num * PAGE_SIZE) as u64;
        let result = self.file.seek(SeekFrom::Start(page_pos));
        if result.is_err() {
            return Err("Error seeking file.".into());
        }

        let page = self.pages[page_num]
            .as_deref()
            .ok_or("Failed to get page.")?;
        let result = self.file.write(page[..size].as_ref());
        if result.is_err() {
            return Err("Error writing file.".into());
        }

        Ok(())
    }
}

pub struct Table {
    pub num_rows: usize,
    pub pager: Pager,
}

impl Table {
    fn new(db_path: &str) -> Self {
        let pager = Pager::open(db_path).expect("Unable to open database file");
        Self {
            num_rows: pager.file_length / ROW_SIZE,
            pager,
        }
    }

    fn row_slot(&mut self, row_num: usize) -> &mut [u8] {
        if row_num >= TABLE_MAX_ROWS {
            panic!("Row {} out of bounds (max {})", row_num, TABLE_MAX_ROWS);
        }

        let page_num = row_num / ROWS_PER_PAGE;
        let row_offset = row_num % ROWS_PER_PAGE;
        let byte_offset = row_offset * ROW_SIZE;

        let page = self
            .pager
            .get(page_num)
            .expect("Unable to get page from pager");
        &mut page[byte_offset..byte_offset + ROW_SIZE]
    }

    fn save(&mut self) -> Result<(), String> {
        let num_full_pages = self.num_rows / ROWS_PER_PAGE;

        for i in 0..num_full_pages {
            if self.pager.pages[i].is_some() {
                self.pager.flush(i, PAGE_SIZE)?;
            }
        }

        let num_additional_rows = self.num_rows % ROWS_PER_PAGE;
        if num_additional_rows > 0 {
            let page_num = num_full_pages;
            if self.pager.pages[page_num].is_some() {
                let size = num_additional_rows * ROW_SIZE;
                self.pager.flush(page_num, size)?;
            }
        }

        Ok(())
    }
}

pub struct Cursor<'a> {
    table: &'a mut Table,
    row_num: usize,
    end_of_table: bool,
}

impl<'a> Cursor<'a> {
    pub fn table_start(table: &'a mut Table) -> Self {
        let end_of_table = table.num_rows == 0;
        Self {
            table,
            row_num: 0,
            end_of_table,
        }
    }

    pub fn table_end(table: &'a mut Table) -> Self {
        let row_num = table.num_rows;
        Self {
            table,
            row_num,
            end_of_table: true,
        }
    }

    pub fn value(&mut self) -> &mut [u8] {
        self.table.row_slot(self.row_num)
    }

    pub fn advance(&mut self) {
        self.row_num += 1;
        if self.row_num >= self.table.num_rows {
            self.end_of_table = true;
        }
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
        if self.row.is_none() {
            return Err("No row to insert.".into());
        }
        let row = self.row.unwrap();
        if table.num_rows >= TABLE_MAX_ROWS {
            return Err("Table full.".into());
        }

        let mut cursor = Cursor::table_end(table);
        let slot = cursor.value();
        let row_bytes: &[u8; ROW_SIZE] = unsafe { std::mem::transmute(&row) };
        slot.copy_from_slice(row_bytes);

        table.num_rows += 1;
        Ok(())
    }

    fn execute_select(&self, table: &mut Table) -> Result<(), String> {
        let mut cursor = Cursor::table_start(table);
        while !cursor.end_of_table {
            let slot = cursor.value();
            let row: &Row = unsafe { &*(slot.as_ptr() as *const Row) };
            println!(
                "({}, {}, {})",
                row.id,
                String::from_utf8_lossy(&row.username).trim_end_matches('\0'),
                String::from_utf8_lossy(&row.email).trim_end_matches('\0')
            );
            cursor.advance();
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
    let db_path = env::args().nth(1).unwrap_or("storage.db".to_string());
    repl(&db_path);
}
