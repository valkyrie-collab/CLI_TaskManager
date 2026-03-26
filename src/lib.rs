mod taskmanager;

use std::env::Args;
use std::fs::{File, OpenOptions};
use std::{env, io::{ self, Write }, process};
use taskmanager::task::Task;
use taskmanager::task::done::Done;
pub fn start_file_ops() {
    let mut log_file: File = OpenOptions::new().create(true).append(true).open("log.txt").unwrap_or_else(|err| {
        println!("Log file cannot access with error: {}", err);
        process::exit(1)
    });
    let o_args: Args = env::args();
    let args: Vec<String> = o_args.collect();

    if args.len() != 3 {
        println!("Required arguments is 3 got {}", args.len());
        return;
    }

    if args[2] == "-c" {
        taskmanager::create_file(&args[1], &mut log_file);
    } else if args[2] == "-a" {
        Task::new().add_task(&mut log_file, &args[1]);
    } else if args[2] == "-g" {
        print!("Enter the the ID: ");
        io::stdout().flush().expect("remove new line try again");

        let mut task_id: String = String::new();
        io::stdin().read_line(&mut task_id).expect("cannot read from the line try again");
        task_id = task_id.trim().parse().unwrap();

        let task: Option<Task> = Task::retrieve_task(&task_id, &args[1], &mut log_file);

        if let Some(t) = task {
            t.show_task();
        } else {
            println!("There is no such task with the id: {}", task_id)
        }

    } else if args[2] == "-u" {
        print!("Give the task Id: ");
        io::stdout().flush().expect("cannot remove new line");

        let mut task_id: String = String::new();
        io::stdin().read_line(&mut task_id).expect("cannot read from the line try again");
        task_id = task_id.trim().parse().unwrap();

        let task: Done = Task::is_acc(&task_id, &args[1], &mut log_file);

        match task {
            Done::Yes => { println!("Successfully task is done!"); }
            Done::No => { println!("Unfortunately no such task is present"); }
            Done::AlreadyDone => { println!("Unfortunately is already done"); }
        }

    } else if args[2] == "-p" {
        let tasks: Vec<Task> = Task::get_accor_to_prio(&args[1], &mut log_file);

        for t in tasks {
            t.show_task();
        }

    } else if args[2] == "-d" {
        taskmanager::clean_file(&args[1], &mut log_file);
    } else if args[2] == "-l" {
        let tasks: Option<Vec<Task>> = Task::get_all_tasks(&args[1], &mut log_file);

        match tasks {
            None => println!("The file is empty to give any value"),
            Some(task) => {

                for t in task {
                    t.show_task();
                }

            }
        }

    } else if args[2] == "-r" {
        print!("Give the task Id: ");
        io::stdout().flush().expect("cannot remove new line");

        let mut task_id: String = String::new();
        io::stdin().read_line(&mut task_id).expect("cannot read from the line try again");
        task_id = task_id.trim().parse().unwrap();

        let is_done: Done = Task::remove_single_task(&task_id, &args[1], &mut log_file);

        if is_done.is_done() {
            println!("Successfully removed value!");
        } else {
            println!("Not Successfully removed value!");
        }
    } else if args[2] == "-e" {
        print!("Give the task Id: ");
        io::stdout().flush().expect("cannot remove new line");

        let mut task_id: String = String::new();
        io::stdin().read_line(&mut task_id).expect("cannot read from the line try again");
        task_id = task_id.trim().parse().unwrap();

        let done: Done = Task::edit_existing_task(&task_id, &args[1], &mut log_file);

        if done.is_done() {
            println!("Successfully updated value!");
        } else {
            println!("Not Successfully updated value!");
        }
    } else {
        println!("Err: There are only \n\t-c = create\n\t-a = append\n\t-g = get particular task with its id\n\t-u = update the task as accomplished\n\t-p = get data as arranged from high to low priority\n\t-l = show all tasks\n\t-r = remove a particular task with id\n\t-e = edit a particular tasks\n\t-d = clear all content from file");
    }
}