#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use std::path::Path;
use is_executable::{IsExecutable};
use std::process::Command;

fn is_in_path(process_name: &str) -> Option<String> {
    let path_env = env::var("PATH").unwrap();
    let dirs: Vec<&str> = path_env.split(":").collect();
    let mut found_exec: bool = false;
    let mut found_dir: &str = "";


    for dir in dirs {
        found_exec = Path::new(format!("{}/{}", dir, process_name).as_str()).is_executable();
        if found_exec {
            found_dir = dir;
            break;
        }
    }

    if found_exec {
        Some(format!("{}/{}", found_dir, process_name))
    } else {
        None
    }
}

fn main() -> io::Result<()> {
    loop {
        print!("$ ");
        io::stdout().flush()?;
        let mut cmd: String = String::new();
        io::stdin().read_line(&mut cmd)?;

        cmd = cmd.replace("\n", "").trim().to_string();

        let mut func_and_args = cmd.split(" ");

        let func = func_and_args.next().unwrap();
        let args: Vec<&str> = func_and_args.collect();

        if func == String::from("type") {
            for arg in args {
                if arg == "exit" || arg == "echo" || arg == "type" || arg == "pwd" {
                    println!("{arg} is a shell builtin");
                    io::stdout().flush()?;
                    continue;
                } else {

                    match is_in_path(arg) {
                        Some(e) => {
                            println!("{arg} is {e}");
                            break;
                        },
                        None => {
                            println!("{arg}: not found");
                        }
                    }
                }
            }

            continue;
        }

        if func == String::from("exit") {
            return Ok(());
        }

        if func == String::from("echo") {
            let mut message = args.iter().fold(String::new(), |mut acc, x| {
                acc.push_str(x);
                acc.push_str(" ");
                acc
            });
            message = message.trim().to_string();
            println!("{}", message);
            io::stdout().flush()?;
            continue;
        }

        if func == String::from("pwd") {
            let dir = env::current_dir()?.to_str().unwrap().to_string();
            println!("{}", dir);
            break;
        }

        match is_in_path(func) {
            Some(_) => {
                let output = Command::new(func)
                    .args(args)
                    .output()?;

                io::stdout().write_all(&output.stdout)?;
                io::stdout().write_all(&output.stderr)?;
            },
            None => {
                println!("{cmd}: command not found");
            }
        }


    }
    io::stdout().flush()?;

    Ok(())
}
