#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut cmd: String = String::new();
        io::stdin().read_line(&mut cmd).unwrap();

        cmd = cmd.replace("\n", "").trim().to_string();

        if cmd == String::from("exit") {
            break;
        }

        println!("{cmd}: command not found");
        io::stdout().flush().unwrap();
    }

}
