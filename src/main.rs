#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use std::path::Path;
use is_executable::IsExecutable;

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
                    let path = env::var("PATH").unwrap();
                    let dirs: Vec<&str> = path.split(":").collect();
                    let mut found_exec: bool = false;
                    for dir in dirs {
                        let path_str = format!("{}/{}", dir, arg);
                        let path = Path::new(path_str.as_str());

                        if IsExecutable::is_executable(path) {
                            println!("{arg} is {}", path.to_str().unwrap());
                            found_exec = true;
                            break;
                        }

                    }
                    if !found_exec {
                        println!("{arg}: not found");
                    }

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
