use std::io;

enum Command {
    Add,
    Show,
    Delete(usize),
}

impl Command {
    fn execute(&self, tasks:&mut Vec<String>){
        match self {
            Command::Add =>{
                println!("");
                println!("write your task : ");
                let mut l=String::new();
                io::stdin()
                    .read_line(&mut l)
                    
                    .expect("cant read the task");
                tasks.push(l.trim().to_string());
                println!();
            }
            Command::Show =>{
                println!("");
                println!("here's your list of tasks");
                for (i,task) in tasks.iter().enumerate() {
                    println!("{}.{}",i+1,task);
                }
                println!("")
            },
            Command::Delete(x) =>{
                tasks.remove(x - 1);
            }
        }
    }
    
}

fn main(){
    let mut tasks: Vec<String> = Vec::new();
    loop{
        
        println!("Select Command by writing its number");
        println!("1. Add Task");
        println!("2. Show Tasks");
        println!("3. Delete task");

        let mut inp = String::new();

        io::stdin()
        .read_line(&mut inp)
        .expect("cant understand your command");
        let inp = inp.trim().to_string();

        if inp == "1" {
            Command::Add.execute(&mut tasks);
        }
        else if inp == "2" {
            Command::Show.execute(&mut tasks);
        }
        else if inp == "3" {
            println!("write number of task you want to delete");

            let mut num = String::new();
            io::stdin()
                .read_line(&mut num)
                .expect("cant find this task");
            let num: usize = match num.trim().parse() {
                Ok(n) => n,
                Err(_) => {
                    println!("введи число");
                    continue;
                }
};

            Command::Delete(num).execute(&mut tasks);
            println!("task was deleted successfully")
        }
    }
}