use std::io::{self, stdin};

fn add_to_do_list(todo_list: &mut Vec<String>) {
    println!("Enter your tasks (type 'q' to quit):");
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let trimmed = input.trim();
        if trimmed == "q" {
            break;
        }
        todo_list.push(trimmed.to_owned());
    }
}

fn list_to_do_list(todo_list: &Vec<String>) {
    if todo_list.is_empty() {
        println!("Your to-do list is empty.");
    } else {
        println!("Your tasks:");
        for (index, task) in todo_list.iter().enumerate() {
            println!("{}: {}", index + 1, task);
        }
    }
}

fn edit_to_do_list(todo_list: &mut Vec<String>) {
    println!("Enter the task number you want to edit:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let index: usize = input.trim().parse().unwrap_or(0);

    if index > 0 && index <= todo_list.len() {
        println!("Enter the new task:");
        let mut new_task = String::new();
        io::stdin().read_line(&mut new_task).unwrap();
        todo_list[index - 1] = new_task.trim().to_owned();
        println!("Task updated successfully.");
    } else {
        println!("Invalid task number.");
    }
}

fn delete_from_to_do_list(todo_list: &mut Vec<String>) {
    println!("Enter the task number you want to delete:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let index: usize = input.trim().parse().unwrap_or(0);

    if index > 0 && index <= todo_list.len() {
        todo_list.remove(index - 1);
        println!("Task deleted successfully.");
    } else {
        println!("Invalid task number.");
    }
}


fn main() {
    let mut todo_list = Vec::new();
    loop {
        println!("\n1. Add Task");
        println!("2. List Tasks");
        println!("3. Edit Task");
        println!("4. Delete Task");
        println!("5. Quit");
        println!("Choose an option:");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        match choice.trim() {
            "1" => add_to_do_list(&mut todo_list),
            "2" => list_to_do_list(&todo_list),
            "3" => edit_to_do_list(&mut todo_list),
            "4" => delete_from_to_do_list(&mut todo_list),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option, please try again."),
        }
    }
}


