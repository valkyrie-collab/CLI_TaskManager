mod sort;
pub mod task;

use std::io::Write;
use std::fs::{File, OpenOptions};
use std::process;
use task::Task;
use task::done::Done;

pub fn create_file(file_name: &String, log_file: &mut File) -> Done {
    let mut file: File = OpenOptions::new().create(true).write(true).open(file_name).unwrap_or_else(|err| {
        Task::add_err_msg(err, log_file);
        process::exit(1);
    });

    write!(file, "[]").unwrap();

    Done::Yes
}

pub fn clean_file(file_name: &String, log_file: &mut File) {
    let mut file: File = OpenOptions::new().write(true).truncate(true).open(file_name).unwrap_or_else(|err| {
        Task::add_err_msg(err, log_file);
        process::exit(1);
    });

    file.write("[]".as_bytes()).unwrap_or_else(|err| {
        Task::add_err_msg(err, log_file);
        process::exit(1);
    });

    println!("Done! File contents are totally cleared");
}