#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut cmd: String = String::new();
        io::stdin().read_line(&mut cmd).unwrap();

        cmd = cmd.replace("\n", "").trim().to_string();

        let mut func_and_args = cmd.split(" ");

        let func = func_and_args.next().unwrap();
        let args: Vec<&str> = func_and_args.collect();

        if func == String::from("type") {
            for arg in args {
                if arg == "exit" || arg == "echo" || arg == "type" {
                    println!("{arg} is a shell builtin");
                    io::stdout().flush().unwrap();
                    continue;
                } else {
                    println!("{arg}: command not found");
                }
            }

            continue;
        }

        if func == String::from("exit") {
            break;
        }

        if func == String::from("echo") {
            let mut message = args.iter().fold(String::new(), |mut acc, x| {
                acc.push_str(x);
                acc.push_str(" ");
                acc
            });
            message = message.trim().to_string();
            println!("{}", message);
            io::stdout().flush().unwrap();
            continue;
        }

        println!("{cmd}: command not found");
        io::stdout().flush().unwrap();
    }
}
