use crate::is_in_path;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::process::Command as OsCommand;
use std::process::exit;
use std::sync::OnceLock;

pub trait Command {
    fn is_built_in(&self) -> bool;
    fn execute(&self, args: Option<Vec<String>>) -> Result<String, Box<dyn Error>>;
}

#[derive(Default)]
pub struct ExitCommand {}

#[derive(Default)]
pub struct EchoCommand {}

#[derive(Default)]
pub struct PwdCommand {}

#[derive(Default)]
pub struct TypeCommand {}

#[derive(Default)]
pub struct ExecutableCommand {
    name: String,
}

#[derive(Default)]
pub struct CdCommand {}

#[derive(Default)]
pub struct NotFoundCommand {
    name: String,
}

impl ExecutableCommand {
    pub fn new(name: String) -> ExecutableCommand {
        Self { name }
    }
}

impl NotFoundCommand {
    pub fn new(name: String) -> NotFoundCommand {
        Self { name }
    }
}

impl Command for ExitCommand {
    fn is_built_in(&self) -> bool {
        true
    }

    fn execute(&self, _args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        exit(0)
    }
}

impl Command for EchoCommand {
    fn is_built_in(&self) -> bool {
        true
    }

    fn execute(&self, args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        match args {
            Some(a) => Ok(a.join(" ") + "\n"),
            None => Ok(String::from("") + "\n"),
        }
    }
}

impl Command for PwdCommand {
    fn is_built_in(&self) -> bool {
        true
    }

    fn execute(&self, _args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        Ok(env::current_dir()?.to_str().unwrap().to_string() + "\n")
    }
}

impl Command for NotFoundCommand {
    fn is_built_in(&self) -> bool {
        false
    }

    fn execute(&self, _args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        Ok(format!("{}: command not found\n", self.name))
    }
}

impl Command for TypeCommand {
    fn is_built_in(&self) -> bool {
        true
    }

    fn execute(&self, args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        let mut message = String::new();
        let factory = get_factory();

        for arg in args.unwrap() {
            let cmd = factory.create(arg.as_str());

            if cmd.is_built_in() {
                message.push_str(format!("{arg} is a shell builtin\n").as_str());
                continue;
            } else {
                match is_in_path(arg.as_str()) {
                    Some(e) => {
                        message.push_str(format!("{arg} is {e}\n").as_str());
                    }
                    None => {
                        message.push_str(format!("{arg}: not found\n").as_str());
                    }
                }
            }
        }
        Ok(message)
    }
}

impl Command for CdCommand {
    fn is_built_in(&self) -> bool {
        true
    }

    fn execute(&self, args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        let uargs = args.unwrap_or(vec![]);

        if uargs.len() > 1 {
            return Err("cd: too many arguments\n".into());
        }

        let dir = uargs.iter().next();

        match dir.map(|s| s.as_str()) {
            None | Some("~") => {
                env::set_current_dir(env::var("HOME")?)?;
                Ok(String::from(""))
            },
            Some(dir) => {
                match env::set_current_dir(&dir) {
                    Ok(_) => {
                        Ok(String::from(""))
                    },
                    Err(_) => {
                        Err(format!("cd: {dir}: No such file or directory\n").into())
                    }
                }
            }
        }




    }
}

type Constructor = fn() -> Box<dyn Command>;

pub struct CommandFactory {
    commands: HashMap<String, Constructor>,
}

impl CommandFactory {
    pub fn new() -> CommandFactory {
        Self {
            commands: HashMap::new(),
        }
    }

    pub fn register<T: Command + Default + 'static>(&mut self, name: &str) {
        self.commands
            .insert(name.to_string(), || Box::new(T::default()));
    }

    pub fn create(&self, name: &str) -> Box<dyn Command> {
        if let Some(constructor) = self.commands.get(name) {
            return constructor();
        }

        if is_in_path(name).is_some() {
            return Box::new(ExecutableCommand::new(name.to_string()));
        }

        Box::new(NotFoundCommand::new(name.to_string()))
    }
}

impl Command for ExecutableCommand {
    fn is_built_in(&self) -> bool {
        false
    }

    fn execute(&self, args: Option<Vec<String>>) -> Result<String, Box<dyn Error>> {
        let mut message = String::new();

        match is_in_path(self.name.as_str()) {
            Some(_) => {
                let output = OsCommand::new(self.name.as_str())
                    .args(args.unwrap())
                    .output()?;
                message = message + &String::from_utf8(output.stdout)?;
                message = message + &String::from_utf8(output.stderr)?;
            }
            None => {
                message = format!("{}: command not found", self.name);
            }
        }

        Ok(message)
    }
}

static FACTORY: OnceLock<CommandFactory> = OnceLock::new();

pub fn get_factory() -> &'static CommandFactory {
    FACTORY.get_or_init(|| {
        let mut factory = CommandFactory::new();
        factory.register::<ExitCommand>("exit");
        factory.register::<EchoCommand>("echo");
        factory.register::<PwdCommand>("pwd");
        factory.register::<TypeCommand>("type");
        factory.register::<CdCommand>("cd");
        factory
    })
}


pub struct CommandParser {}

pub struct ParsedCommand {
    pub command: String,
    pub args: Vec<String>,
}

impl CommandParser {
    fn clean_concatenated_quotes(input: String) -> String {
        let mut iter = input.chars().peekable();
        let mut result = String::new();

        while let Some( t) = iter.next() {
            match iter.peek() {
                Some(v) => {
                    if t == '\'' && t == *v {
                        iter.next(); // Go to c and continue
                        continue;
                    }

                    result.push(t);
                },
                None => {
                    result.push(t);
                }
            };
        };

        result
    }

    pub fn parse_input(input: String) -> (String, Option<Vec<String>>) {
        let cleaned_input = Self::clean_concatenated_quotes(input.trim().to_string());
        let mut cmd_and_args: Vec<String> = vec![];
        let mut acc: String = String::new();
        let mut prev_char: Option<char> = None;

        let mut found_quote: bool = false;
        let mut chars_iter = cleaned_input.chars().peekable();


        while let Some(t) = chars_iter.next() {
            if t == '\'' && prev_char.is_some_and(|x| x == '\'') {
                prev_char = Some('W'); // Special char for '' quoutes
                continue;
            }
            // Opening the quote
            if t == '\'' && prev_char.is_some_and(|x| x != '\'') && !found_quote {
                prev_char = Some('\'');
                found_quote = true;
                continue;
            }
            // Closing the quote
            if t == '\'' && prev_char.is_some_and(|x| x != '\'') && found_quote {
                prev_char = Some('\'');
                found_quote = false;
                cmd_and_args.push(acc.clone());
                acc.clear();
                continue;
            }
            // Inside single quotes
            if found_quote {
                acc.push(t);
                prev_char = Some(t);
                continue;
            }
            if t == ' ' && prev_char.is_some_and(|x| x == ' ') {
                continue;
            } else if t == ' ' {
                if acc.is_empty() { // Awful hack
                    prev_char = Some(' ');
                    continue;
                }
                cmd_and_args.push(acc.clone());
                acc.clear();
                prev_char = Some(' ');

                continue;
            } else {
                acc.push(t);
                prev_char = Some(t);
            }
        }

        if !acc.is_empty() {
            cmd_and_args.push(acc.clone());
        }


        let mut cmd_args_iter = cmd_and_args.iter();

        let cmd = cmd_args_iter.next().unwrap().to_string();

        if cmd_args_iter.len() > 0 {
            (cmd, Some(cmd_args_iter.map(|e| e.to_string()).collect()))
        } else {
            (cmd, None)
        }
    }

    fn get_command(input: &String) -> String {
        let cmd: String = input.chars().take_while(|&x| x != ' ').collect();

        cmd.replace('\n', "")
    }

    fn get_args(input: &String) -> String {
        let args: String = input.chars().skip_while(|x| x != &' ').skip(1).collect();

        args.trim().to_string()
    }

    pub fn parse_input_2(input: String) -> ParsedCommand {
        let command = Self::get_command(&input);
        let raw_args = Self::get_args(&input);
        let mut acc: String = String::new();
        let mut args: Vec<String> = vec![];
        // echo que   tal "hola    '' desde aca a""a " hello '    ''' a
        // que tal hola    '' desde aca aa  hello      a

        // echo que   tal 'hola    "" desde aca a''a " hello '    '' a
        // que tal hola    "" desde aca aa " hello   a
        let mut in_qoute_mode = false;
        let mut in_double_quote_mode = false;
        let mut itr = raw_args.chars();

        while let Some(t) = itr.next() {
            if t == '\'' && !in_qoute_mode && !in_double_quote_mode {
                in_qoute_mode = true;
                continue;
            }

            if t == '\'' && in_qoute_mode && !in_double_quote_mode {
                in_qoute_mode = false;
                continue;
            }

            if in_qoute_mode && !in_double_quote_mode {
                acc.push(t);
                continue;
            }

            if t == '\"' && !in_double_quote_mode && !in_qoute_mode {
                in_double_quote_mode = true;
                continue;
            }

            if t == '\"' && in_double_quote_mode && !in_qoute_mode {
                in_double_quote_mode = false;
                continue;
            }

            if in_double_quote_mode && !in_qoute_mode {
                acc.push(t);
                continue;
            }

            if t == ' ' {
                if !acc.is_empty() {
                    args.push(acc.clone());
                    acc.clear();

                }
                continue;
            }
            acc.push(t);
        }

        args.push(acc);

        ParsedCommand{
            command,
            args,

        }
    }
}