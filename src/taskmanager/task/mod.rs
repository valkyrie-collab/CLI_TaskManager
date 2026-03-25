pub mod done;
pub mod priority;

use std::fs::{File, OpenOptions};
use std::io::{Error, Read, Write};
use std::{io, process};
use chrono::Local;
use serde::{Deserialize, Serialize};
use priority::Priority;
use done::Done;
use crate::taskmanager::sort;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    id: String,
    content: String,
    pub priority: Priority,
    accomplished: bool
}

impl Task {
    pub fn new() -> Self {
        Task {
            id: String::new(),
            content: String::new(),
            priority: Priority::Low,
            accomplished: false
        }
    }

    pub fn add_err_msg(err: Error, log_file: &mut File) {
        let cur_time: String = Local::now().format("%d-%m-%Y %H:%M:%S").to_string();
        writeln!(log_file, "At {} The Err: {}", cur_time, err).unwrap();
    }

    pub fn add_task(mut self, log_file: &mut File, file_name: &String) {
        let mut file: File = File::open(file_name).unwrap_or_else(|e| {
            Self::add_err_msg(e, log_file);
            process::exit(1);
        });
        let mut contents: String = String::new();
        file.read_to_string(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut tasks: Vec<Task> = serde_json::from_str(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        file = OpenOptions::new().write(true).truncate(true).open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        loop {
            print!("Enter the Task ID: ");
            io::stdout().flush().unwrap_or_else(|err|{
                println!("Err: {}", err);
                process::exit(1);
            });
            io::stdin().read_line(&mut self.id).unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            self.id = self.id.trim().parse().unwrap();
            let mut is_present: bool = false;

            for t in &tasks {

                if t.id == self.id {
                    is_present = true;
                    println!("Id already present try again with new Id");
                }

            }

            if !is_present {
                break;
            }
        }

        print!("Enter the contents: ");
        io::stdout().flush().unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        io::stdin().read_line(&mut self.content).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        self.content = self.content.trim().parse().unwrap();

        loop {
            print!("Select priority (H, M or L): ");
            io::stdout().flush().unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            let mut priority: [u8; 1] = [0; 1];
            io::stdin().read_exact(&mut priority).unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            let mut _buffer: String = String::new();
            io::stdin().read_line(&mut _buffer ).unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            let mut is_visited: bool = false;

            self.priority = if priority[0] == 'h' as u8 || priority[0] == 'H' as u8 {
                is_visited = true;
                Priority::High
            } else if priority[0] == 'm' as u8 || priority[0] == 'M' as u8 {
                is_visited = true;
                Priority::Medium
            } else if priority[0] == 'l' as u8 || priority[0] == 'L' as u8{
                is_visited = true;
                Priority::Low
            } else {
                Priority::Low
            };

            if is_visited {
                break;
            } else {
                println!("Select h/H or m/M or l/L only and try again");
            };

        }

        loop {
            print!("Select priority (Y or N): ");
            io::stdout().flush().unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            let mut acc: [u8; 1] = [0; 1];
            io::stdin().read_exact(&mut acc).unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            let mut _buffer: String = String::new();
            io::stdin().read_line(&mut _buffer ).unwrap_or_else(|err| {
                Self::add_err_msg(err, log_file);
                process::exit(1);
            });
            let mut is_visited: bool = false;

            self.accomplished = if acc[0] == 'y' as u8 || acc[0] == 'Y' as u8 {
                is_visited = true;
                true
            } else if acc[0] == 'n' as u8 || acc[0] == 'N' as u8 {
                is_visited = true;
                false
            } else {
                false
            };

            if is_visited {
                break;
            } else {
                println!("Select Y/n only and try again");
            }

        }

        tasks.push(self);
        serde_json::to_writer_pretty(file, &tasks).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });
    }

    fn prio_is(prio: &Priority) -> String {

        match prio {
            Priority::High => { String::from("High") }
            Priority::Medium => { String::from("Medium") }
            Priority::Low => { String::from("Low") }
        }

    }

    pub fn retrieve_task(task_id: &String, file_name: &String, log_file: &mut File) -> Option<Task> {
        let mut task: Option<Task> = None;
        let mut file: File = File::open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        let mut contents: String = String::new();
        file.read_to_string(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        let tasks: Vec<Task> = serde_json::from_str(&contents).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        for t in tasks {

            if &t.id == task_id {
                task = Some(t);
                break;
            }

        }

        task
    }

    pub fn is_acc(task_id: &String, file_name: &String, log_file: &mut File) -> Done {
        let mut is_done: Done = Done::No;
        let mut file: File = File::open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut content: String = String::new();
        file.read_to_string(&mut content).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut contents: Vec<Task> = serde_json::from_str(&content).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        file = OpenOptions::new().write(true).truncate(true).open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        for t in &mut contents {

            if task_id == &t.id {

                if t.accomplished {
                    is_done = Done::AlreadyDone;
                    break;
                }

                t.accomplished = true;
                is_done = Done::Yes;
                break;
            }

        }

        serde_json::to_writer_pretty(file, &contents).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        is_done
    }

    pub fn get_accor_to_prio(file_name: &String, log_file: &mut File) -> Vec<Task> {
        let mut file: File = File::open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        let mut contents: String = String::new();
        file.read_to_string(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut all_tasks: Vec<Task> = serde_json::from_str(&contents).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });
        let len: usize = all_tasks.len();
        sort::sort(&mut all_tasks, 0, len - 1);

        all_tasks
    }

    pub fn show_task(&self) {
        println!("\nid: {},\ncontent: {},\npriority: {},\naccomplished: {}\n",
                 &self.id, &self.content, Self::prio_is(&self.priority), self.accomplished);
    }

    pub fn get_all_tasks(file_name: &String, log_file: &mut File) -> Option<Vec<Task>> {
        let mut file: File = File::open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut contents: String = String::new();
        file.read_to_string(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        let tasks: Option<Vec<Task>> = match serde_json::from_str(&contents) {
            Ok(vt) => Some(vt),
            Err(_) => None
        };

        if let Some(vt) = &tasks {

            if vt.is_empty() {
                return None;
            }

        }

        tasks
    }

    pub fn remove_single_task(task_id: &String, file_name: &String, log_file: &mut File) -> Done {
        let mut file: File = File::open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut contents: String = String::new();
        file.read_to_string(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let org_tasks: Vec<Task> = serde_json::from_str(&contents).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        if org_tasks.is_empty() {
            return Done::No;
        }

        let mut new_tasks: Vec<Task> = Vec::with_capacity(org_tasks.len());
        let mut is_present: bool = false;

        for t in org_tasks {

            if task_id == &t.id {
                is_present = true;
                continue;
            }

            new_tasks.push(t);
        }

        file = OpenOptions::new().write(true).truncate(true).open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        serde_json::to_writer_pretty(file, &new_tasks).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        if is_present {
            return Done::Yes;
        }

        Done::No
    }

    pub fn edit_existing_task(task_id: &String, file_name: &String, log_file: &mut File) -> Done {
        let mut file: File = File::open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });

        let mut contents: String = String::new();
        file.read_to_string(&mut contents).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        let mut tasks: Vec<Task> = serde_json::from_str(&contents).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        let mut is_done_visited: bool = true;
        let mut is_found: bool = false;

        for t in &mut tasks {

            if &t.id == task_id {
                is_found = true;
                Self::show_task(t);
                println!();
                print!("To update task with id: {}\n\tc to add new content\n\tp change priority\n\ta to change accomplished\n\tEnter your choice: ", &t.id);
                io::stdout().flush().expect("cannot flush new line");

                let mut choice: [u8; 1] = [0; 1];
                io::stdin().read_exact(&mut choice).unwrap_or_else(|err| {
                    Self::add_err_msg(err, log_file);
                    process::exit(1);
                });
                io::stdin().read_line(&mut String::new()).expect("cannot clear new line");
                println!();
                let mut ch: char = choice[0] as char;

                if ch == 'C' || ch == 'P' || ch == 'A' {
                    ch = (97 + (ch as u8 - 65)) as char;
                }

                loop {

                    match ch {
                        'c' => {
                            print!("Enter the new contents: ");
                            io::stdout().flush().expect("cannot flush new line");

                            let mut contents: String = String::new();
                            io::stdin().read_line(&mut contents).unwrap_or_else(|err| {
                                Self::add_err_msg(err, log_file);
                                process::exit(1);
                            });

                            t.content = contents.trim().parse().unwrap();
                        }
                        'p' => {

                            loop {
                                print!("Select new priority (H, M or L): ");
                                io::stdout().flush().unwrap_or_else(|err| {
                                    Self::add_err_msg(err, log_file);
                                    process::exit(1);
                                });
                                let mut priority: [u8; 1] = [0; 1];
                                io::stdin().read_exact(&mut priority).unwrap_or_else(|err| {
                                    Self::add_err_msg(err, log_file);
                                    process::exit(1);
                                });
                                io::stdin().read_line(&mut String::new()).expect("cannot clear new line");

                                let mut is_visited: bool = false;

                                t.priority = if priority[0] == 'h' as u8 || priority[0] == 'H' as u8 {
                                    is_visited = true;
                                    Priority::High
                                } else if priority[0] == 'm' as u8 || priority[0] == 'M' as u8 {
                                    is_visited = true;
                                    Priority::Medium
                                } else if priority[0] == 'l' as u8 || priority[0] == 'L' as u8{
                                    is_visited = true;
                                    Priority::Low
                                } else {
                                    Priority::Low
                                };

                                if is_visited {
                                    break;
                                } else {
                                    println!("Select h/H or m/M or l/L only and try again");
                                };

                            }

                        }
                        'a' => {

                            loop {
                                print!("Select accomplished (Y or N): ");
                                io::stdout().flush().unwrap_or_else(|err| {
                                    Self::add_err_msg(err, log_file);
                                    process::exit(1);
                                });
                                let mut acc: [u8; 1] = [0; 1];
                                io::stdin().read_exact(&mut acc).unwrap_or_else(|err| {
                                    Self::add_err_msg(err, log_file);
                                    process::exit(1);
                                });
                                io::stdin().read_line(&mut String::new()).expect("cannot clear new line");

                                let mut is_visited: bool = false;

                                t.accomplished = if acc[0] == 'y' as u8 || acc[0] == 'Y' as u8 {
                                    is_visited = true;
                                    true
                                } else if acc[0] == 'n' as u8 || acc[0] == 'N' as u8 {
                                    is_visited = true;
                                    false
                                } else {
                                    false
                                };

                                if is_visited {
                                    break;
                                } else {
                                    println!("Select Y/n only and try again");
                                }

                            }

                        }
                        'd' => {
                            println!("The program is stopped successfully");
                            return Done::No;
                        }
                        _ => {
                            is_done_visited = false;
                            println!("Select c/C or p/P or a/A and try again")
                        }
                    }

                    if is_done_visited {
                        break;
                    }

                }

            }

            if is_found {
                break;
            }

        }

        if !is_found {
            return Done::No;
        }

        file = OpenOptions::new().write(true).truncate(true).open(file_name).unwrap_or_else(|err| {
            Self::add_err_msg(err, log_file);
            process::exit(1);
        });
        serde_json::to_writer_pretty(file, &tasks).unwrap_or_else(|err| {
            Self::add_err_msg(Error::from(err), log_file);
            process::exit(1);
        });

        Done::Yes
    }
}
