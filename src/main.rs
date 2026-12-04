mod model;
use crate::model::get_factory;

use is_executable::IsExecutable;
use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::path::Path;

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
        let args: Option<Vec<String>> = Some(func_and_args.map(|x| x.to_string()).collect());

        let command = get_factory().create(func);

        match command.execute(args) {
            Ok(message) => println! ("{}", message),
            Err(error) => println! ("{}", error),
        };
        io::stdout().flush()?;

        continue;
    }
}
