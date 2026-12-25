use clap::Parser;
use colored::Colorize;

use string_types::{NonEmptyString, TrimmedString};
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
struct CommandReturn<'a> {
    prog_vars: ProgramVariables<'a>,
    result: CommandResult,
}

struct CommandLineArguments(Vec<String>);
impl From<Vec<String>> for CommandLineArguments {
    fn from(value: Vec<String>) -> Self {
        Self(value)
    }
}

impl From<Vec<&str>> for CommandLineArguments {
    fn from(value: Vec<&str>) -> Self {
        Self(value.iter().map(|s| s.to_string()).collect())
    }
}

impl CommandLineArguments {
    fn try_parse_to<T: Parser>(&self) -> Result<T, Option<KnownError>> {
        T::try_parse_from(self.0.clone())
            .map_err(|err|
                err.kind()
                   .as_str()
                   .map(|err_string| err_string.into())
            )
    }

    fn cmd_name(&self) -> String {
        self.to_vec()[0].clone()
    }

    fn to_vec(&self) -> Vec<String> {
        self.0.clone()
    }
}

trait Command {
    fn name(&self) -> &'static str;
    fn about(&self) -> &'static str;
    fn usage(&self) -> Option<&'static str>;
    fn run<'a>(&'a self, prog_vars: ProgramVariables<'a>, args: &CommandLineArguments) -> CommandReturn<'a>;
}

/*    COMMANDS WITH ARGUMENTS    */

use crate::game::Game;
use crate::vec2::Vec2;

struct MoveCommand;
impl Command for MoveCommand {
    fn name(&self) -> &'static str { "mv" }
    fn about(&self) -> &'static str { "A command for moving pieces around" }
    fn usage(&self) -> Option<&'static str> { Some("[pos-x] [pos-y] [mov-x] [mov-y]") }

    fn run<'a>(&'a self, mut prog_vars: ProgramVariables<'a>, args: &CommandLineArguments) -> CommandReturn<'a> {
        use clap::Parser;
        #[derive(Parser)]
        struct MoveCmdArgs {
            from_pos_x: u32,
            from_pos_y: u32,
            to_pos_x: u32,
            to_pos_y: u32,
        }

        let parsed_input_res = MoveCmdArgs::try_parse_from(args.to_vec());
    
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
    fn run<'a>(&'a self, prog_vars: ProgramVariables<'a>, args: &CommandLineArguments) -> CommandReturn<'a> {
        use clap::Parser;
        #[derive(Parser)]
        struct HelpCommandArgs {
            command: String,
        }

        let result = args.try_parse_to::<HelpCommandArgs>();
        if result.is_err() {
            let err = result.err().unwrap();
            return prog_vars.with_result(Err(err));
        }

        let command = result.ok().unwrap().command;

        let var_command = prog_vars.commands.find(&command);
        match var_command {
            Some(found) => {
                println!("{}: {}", "About".blue(), found.about());
                prog_vars.with_result(Ok(None))
            }
            None => prog_vars.with_result(Err(Some(
                        format!("Command \"{}\" does not exist, therefore there is no about for it", command)
                        .into())
                    )),
        }
    }
}

struct EchoCommand;
impl Command for EchoCommand {
    fn name(&self) -> &'static str { "echo" }
    fn about(&self) -> &'static str { "Prints something according to the single argument passed" }
    fn usage(&self) -> Option<&'static str> { Some("$[variable]") }
    fn run<'a>(&'a self, prog_vars: ProgramVariables<'a>, args: &CommandLineArguments) -> CommandReturn<'a> {
        use clap::Parser;
        #[derive(Parser)]
        struct VariablePassed {
            var: String,
        }

        let result = args.try_parse_to::<VariablePassed>();
        if result.is_err() {
            let err = result.err().unwrap();
            return prog_vars.with_result(Err(err));
        }

        let variable = result.ok().unwrap().var;
        
        prog_vars.with_result(Ok(Some(format!("Got variable: {}", variable).into())))
    }
}

/*    COMMANDS WITHOUT ARGUMENTS    */

#[derive(Parser)]
struct TakesNoArguments;

impl TakesNoArguments {
    fn error_if_supplied(args: &CommandLineArguments) -> CommandResult {
        if args.to_vec().len() == 1 {
            Ok(None)
        } else {
            Err(Some("Arguments were supplied when the command does not use them".into()))
        }
    }
}

struct ExitCommand;
impl Command for ExitCommand {
    fn name(&self) -> &'static str { "exit" }
    fn about(&self) -> &'static str { "Exits the program" }
    fn usage(&self) -> Option<&'static str> { None }
    fn run<'a>(&'a self, mut prog_vars: ProgramVariables<'a>, args: &CommandLineArguments) -> CommandReturn<'a> {
        let no_args_result = TakesNoArguments::error_if_supplied(args);
        if no_args_result.is_err() {
            return prog_vars.with_result(no_args_result);
        }
        
        prog_vars.is_running = false;
        prog_vars.with_result(Ok(Some("Bye bye!".into())))
    }
}
struct VersionCommand;
impl Command for VersionCommand {
    fn name(&self) -> &'static str { "version" }
    fn about(&self) -> &'static str { "Displays the current version of the program" }
    fn usage(&self) -> Option<&'static str> { None }
    fn run<'a>(&'a self, prog_vars: ProgramVariables<'a>, args: &CommandLineArguments) -> CommandReturn<'a> {
        let no_args_result = TakesNoArguments::error_if_supplied(args);
        if no_args_result.is_err() {
            return prog_vars.with_result(no_args_result);
        }

        println!("{} {}: {}",
            prog_vars.program_name.to_string().bold(),
            "version".bold(),
            prog_vars.version);

        prog_vars.with_result(Ok(None))
    }
}


struct ProgramCommands(Vec<Box<dyn Command>>);
impl ProgramCommands {
    fn find(&self, name: &str) -> Option<&Box<dyn Command>> {
        self.0.iter().find( |cmd|
            cmd.name() == name
        )
    }

    fn run<'a>(&'a self, prog_vars: ProgramVariables<'a>, input: &CommandLineArguments) -> CommandReturn<'a> {
        match self.find(&input.to_vec()[0]) {
            Some(cmd) => cmd.run(prog_vars, input),
            None => prog_vars.with_result(Err(Some(format!("Command \"{}\" does not exist", input.to_vec()[0]).into()))),
        }
    }
}

impl Default for ProgramCommands {
    fn default() -> Self {
        Self(vec![
            Box::new(MoveCommand),
            Box::new(HelpCommand),
            Box::new(EchoCommand),
            Box::new(ExitCommand),
            Box::new(VersionCommand),
        ])
    }
}

use crate::config::Config;
#[derive(Clone)]
struct ProgramVariables<'a> {
    config: Config,
    game: Game,
    commands: &'a ProgramCommands,
    is_running: bool,
    version: NonEmptyString,
    program_name: NonEmptyString,
}

impl<'a> ProgramVariables<'a> {
    fn with_result(self, result: CommandResult) -> CommandReturn<'a> {
        CommandReturn { prog_vars: self, result }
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
            
            if line_as_string.chars().into_iter().all(|ch| ch.is_whitespace()) {
                return prog_vars.with_result(Ok(None));
            }

            let args = line_as_string.split_whitespace().collect::<Vec<_>>().into();
            let cmd_return = prog_vars.commands.run(prog_vars, &args);
            cmd_return
        },
        Err(error) => prog_vars.with_result(Err(Some(error.to_string().into()))),
    }
}

pub fn program_loop() {
    let mut all_prog_vars = ProgramVariables {
        game: Game::start_pos(),
        config: Config::new(),
        commands: &ProgramCommands::default(),
        is_running: true,
        version: NonEmptyString::from_str("0.1").expect("please provide a non empty version string"),
        program_name: NonEmptyString::from_str("shess").expect("please provide a non empty program name"),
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
