use colored::Colorize;

use string_types::TrimmedString;
struct CommandMessage(TrimmedString);

impl From<TrimmedString> for CommandMessage {
    fn from(value: TrimmedString) -> Self {
        Self(value)
    }
}

impl From<&str> for CommandMessage {
    fn from(value: &str) -> Self {
        Self(TrimmedString::from_str(value)
            .expect("Could not create the message because the string provided was not trimmed"))
    }
}

impl From<String> for CommandMessage {
    fn from(value: String) -> Self {
        Self(TrimmedString::from_str(&value.to_string())
            .expect("Could not create the message because the string provided was not trimmed"))
    }
}

use std::fmt::Display;
use std::str::FromStr;
impl Display for CommandMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}: {}", "Message".blue(), self.0)
    }
}

struct KnownError {
    error: TrimmedString,
    help: Option<TrimmedString>,
}

impl KnownError {
    fn help(self, help: TrimmedString) -> Self {
        Self { help: Some(help), ..self }
    }
}

impl From<TrimmedString> for KnownError {
    fn from(value: TrimmedString) -> Self {
        Self { error: value, help: None }
    }
}

impl From<&str> for KnownError {
    fn from(value: &str) -> Self {
        Self {
            error: TrimmedString::from_str(value)
                    .expect("Could not create the message because the string provided was not trimmed"),
            help: None
        }
    }
}

impl From<String> for KnownError {
    fn from(value: String) -> Self {
        Self {
            error: TrimmedString::from_str(&value)
                    .expect("Could not create the message because the string provided was not trimmed"),
            help: None
        }
    }
}

impl Display for KnownError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.help {
            Some(ref help) => writeln!(f, "{}: {}\n{}: {}", "Error".red(), self.error, "Help".yellow(), help),
            None => writeln!(f, "{}: {}", "Error".red(), self.error),
        }
    }
}

type CommandResult = Result<Option<CommandMessage>, Option<KnownError>>;
struct CommandReturn {
    prog_vars: ProgramVariables,
    result: CommandResult,
}

trait Command {
    fn name(&self) -> &'static str;
    fn about(&self) -> &'static str;
    fn usage(&self) -> Option<&'static str>;
    fn run<'a>(&self, prog_vars: ProgramVariables, _: &Vec<&str>) -> CommandReturn;
}

use crate::game::Game;
use crate::vec2::Vec2;

struct MoveCommand;
impl Command for MoveCommand {
    fn name(&self) -> &'static str { "mv" }
    fn about(&self) -> &'static str { "A command for moving pieces around" }
    fn usage(&self) -> Option<&'static str> { Some("[pos-x] [pos-y] [mov-x] [mov-y]") }

    fn run(&self, mut prog_vars: ProgramVariables, input: &Vec<&str>) -> CommandReturn {
        use clap::Parser;
        #[derive(Parser)]
        struct MoveCmdArgs {
            from_pos_x: u32,
            from_pos_y: u32,
            to_pos_x: u32,
            to_pos_y: u32,
        }

        let parsed_input_res = MoveCmdArgs::try_parse_from(input);
    
        if parsed_input_res.is_err() {
            let err = parsed_input_res.err().unwrap().kind();
            return prog_vars.with_result(Err(err.as_str().map(|err| err.into())));
        }

        let parsed_input = parsed_input_res.ok().unwrap();

        use crate::moverules::InputtedMove;
        let inputted_move = InputtedMove {
            from_pos: Vec2 {
                x: parsed_input.from_pos_x as i32,
                y: parsed_input.from_pos_y as i32
            },
            to_pos: Vec2 {
                x: parsed_input.to_pos_x as i32,
                y: parsed_input.to_pos_y as i32
            } + Vec2 {
                x: parsed_input.from_pos_x as i32,
                y: parsed_input.from_pos_y as i32
            },
        };

        let res = inputted_move.try_to_valid(&prog_vars.game);
        if res.is_err() {
            return prog_vars.with_result(Err(Some(
                        res.err()
                            .unwrap()
                            .move_err()
                            .to_string()
                            .into())
                    ));
        }
        let res = res.ok().unwrap();

        prog_vars.game.moves.push(res);
        
        prog_vars.with_result(Ok(None))
    }
}

struct HelpCommand;
impl Command for HelpCommand {
    fn name(&self) -> &'static str { "help" }
    fn about(&self) -> &'static str { "Give help for a command" }
    fn usage(&self) -> Option<&'static str> { Some("[command]") }
    fn run(&self, prog_vars: ProgramVariables, input: &Vec<&str>) -> CommandReturn {
        use clap::Parser;
        #[derive(Parser)]
        struct HelpCommandArgs {
            command: String,
        }
        
        let result = HelpCommandArgs::try_parse_from(input);
        if result.is_err() {
            let err = result.err().unwrap().kind();
            return prog_vars.with_result(Err(err.as_str().map(|error|
                    error
                        .to_string()
                        .into()
            )));
        }

        let command = result.unwrap().command;
        println!("Got about: {}", command);

        let var_command = prog_vars.commands.find(&command);
        match var_command {
            Some(found) => {
                println!("About: {}", found.about());
                prog_vars.with_result(Ok(None))
            }
            None => prog_vars.with_result(Err(Some(
                        format!("Command \"{}\" does not exist, therefore there is no about for it", command)
                        .into())
                    )),
        }
    }
}

struct ExitCommand;
impl Command for ExitCommand {
    fn name(&self) -> &'static str { "exit" }
    fn about(&self) -> &'static str { "Exits the program" }
    fn usage(&self) -> Option<&'static str> { None }
    fn run(&self, mut prog_vars: ProgramVariables, _: &Vec<&str>) -> CommandReturn {
        prog_vars.is_running = false;
        prog_vars.with_result(Ok(Some("Bye bye!".into())))
    }
}

struct EchoCommand;
impl Command for EchoCommand {
    fn name(&self) -> &'static str { "echo" }
    fn about(&self) -> &'static str { "Prints something according to the single argument passed" }
    fn usage(&self) -> Option<&'static str> { Some("$[variable]") }
    fn run(&self, prog_vars: ProgramVariables, input: &Vec<&str>) -> CommandReturn {
        use clap::Parser;
        #[derive(Parser)]
        struct VariablePassed {
            var: String,
        }
        
        let result = VariablePassed::try_parse_from(input);
        if result.is_err() {
            let err = result.err().unwrap().kind();
            return prog_vars.with_result(Err(err.as_str().map(|error|
                    error
                        .to_string()
                        .into()
            )));
        }
        let variable = result.unwrap().var;
        
        prog_vars.with_result(Ok(Some(format!("Got variable: {}", variable).into())))
    }
}

struct ProgramCommands(Vec<Box<dyn Command>>);
impl ProgramCommands {
    fn find(&self, name: &str) -> Option<&Box<dyn Command>> {
        self.0.iter().find( |cmd|
            cmd.name() == name
        )
    }

    fn run(&self, prog_vars: ProgramVariables, input: &Vec<&str>) -> CommandReturn {
        match self.find(input[0]) {
            Some(cmd) => cmd.run(prog_vars, input),
            None => prog_vars.with_result(Err(Some(format!("Command {} does not exist", input[0]).into()))),
        }
    }
}

impl Default for ProgramCommands {
    fn default() -> Self {
        Self(vec![
            Box::new(MoveCommand),
            Box::new(HelpCommand),
            Box::new(ExitCommand),
            Box::new(EchoCommand),
        ])
    }
}

use crate::config::Config;
struct ProgramVariables<'a> {
    config: Config,
    game: Game,
    commands: &'a ProgramCommands,
    is_running: bool,
}

impl ProgramVariables {
    fn with_result(self, result: CommandResult) -> CommandReturn {
        CommandReturn { prog_vars: self, result }
    }
}

impl Default for ProgramVariables {
    fn default() -> Self {
        Self {
            config: Config::new(),
            game: Game::new(),
            commands: ProgramCommands::default(),
            is_running: true,
        }
    }
}

mod input {
    pub struct LineGot(String);

    use std::io;
    impl LineGot {
        pub fn new() -> Result<Self, io::Error> {
            use std::io;
            let mut buffer = String::new();
            let stdin = io::stdin();
            stdin.read_line(&mut buffer)?;
            Ok(Self(buffer))
        }

        pub fn get(&self) -> String {
            self.0.clone()
        }
    }
}

fn get_line_and_run(prog_vars: ProgramVariables) -> CommandReturn {
    let line = input::LineGot::new();

    match line {
        Ok(got) => {
            let line_as_string = got.get();
            let split = line_as_string.split_whitespace().collect();
            let cmd_return = prog_vars.commands.run(prog_vars, &split);
            cmd_return
        },
        Err(error) => prog_vars.with_result(Err(Some(error.to_string().into()))),
    }
}

pub fn program_loop() {
    let mut all_prog_vars = ProgramVariables {
        game: Game::start_pos(),
        config: Config::new(),
        commands: &ProgramCommands::get(),
        is_running: true,
    };

    while all_prog_vars.is_running {
        use colored::Colorize;
        print!("{} ", "$".green());
        use std::io;
        use std::io::Write;
        io::stdout().flush().expect("Could not flush output");

        let cmd_return = get_line_and_run(all_prog_vars.clone());
        match cmd_return.result {
            Ok(ref ok) => match ok {
                Some(msg) => print!("{msg}"),
                None => {},
            },
            Err(ref err) => match err {
                Some(err) => print!("{err}"),
                None => {},
            }
        }

        all_prog_vars = cmd_return.prog_vars;
    }
}
