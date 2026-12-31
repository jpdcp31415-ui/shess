use clap::Parser;
use colored::Colorize;

use string_types::{IdentifierStr, NonEmptyString, TrimmedString};
struct CommandMessage(TrimmedString);

impl From<TrimmedString> for CommandMessage {
    fn from(value: TrimmedString) -> Self {
        Self(value)
    }
}

static NON_TRIMMED_STRING_ERROR: &str = "please provide a trimmed string";

impl From<&str> for CommandMessage {
    fn from(value: &str) -> Self {
        Self(TrimmedString::from_str(value)
            .expect(NON_TRIMMED_STRING_ERROR))
    }
}

impl From<String> for CommandMessage {
    fn from(value: String) -> Self {
        Self(TrimmedString::from_str(&value.to_string())
            .expect(NON_TRIMMED_STRING_ERROR))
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
    #[must_use]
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
                    .expect(NON_TRIMMED_STRING_ERROR),
            help: None
        }
    }
}

impl From<String> for KnownError {
    fn from(value: String) -> Self {
        Self {
            error: TrimmedString::from_str(&value)
                    .expect(NON_TRIMMED_STRING_ERROR),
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
    #[must_use]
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

    #[must_use]
    fn to_vec(&self) -> Vec<String> {
        self.0.clone()
    }
}

trait Command {
    fn name(&self) -> TrimmedString;
    fn about(&self) -> TrimmedString;
    fn usage(&self) -> Option<TrimmedString>;

    #[must_use]
    fn run(
        &self,
        immut_vars: &ImmutProgVars,
        mut_vars: &mut MutProgVars,
        args: &CommandLineArguments
    ) -> CommandResult;
}

/*    COMMANDS WITH ARGUMENTS    */

use crate::boardtheme::{AllBoardThemes, StrTileFillReplace};
use crate::game::Game;
use crate::vec2::Vec2;

struct MoveCommand;
impl Command for MoveCommand {
    fn name(&self) -> &'static str { "mv" }
    fn about(&self) -> &'static str { "A command for moving pieces around" }
    fn usage(&self) -> Option<&'static str> { Some("[pos-x] [pos-y] [mov-x] [mov-y]") }

    fn run(
        &self,
        _: &ImmutProgVars,
        mut_vars: &mut MutProgVars,
        args: &CommandLineArguments
    ) -> CommandResult {
        use clap::Parser;
        #[derive(Parser)]
        struct MoveCmdArgs {
            from_pos_x: u32,
            from_pos_y: u32,
            to_pos_x: u32,
            to_pos_y: u32,
        }

        let parsed_input = MoveCmdArgs::try_parse_from(
            args.to_vec()
        ).map_err(|err|
            err.kind()
                .as_str()
                .map(|err|
                    err.into()
                )
        )?;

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

        let res = inputted_move.try_to_valid(&mut_vars.game);
        if res.is_err() {
            return Err(Some(
                        res.err()
                            .unwrap()
                            .move_err()
                            .to_string()
                            .into())
                    );
        }
        let mov = res.ok().unwrap();
        mut_vars.game.move_piece(&mov);
        mut_vars.game.moves.push(mov);

        let theme = AllBoardThemes::find(
            IdentifierStr::from_str(&mut_vars.config.board_theme)
                .expect("could not make the string")
        ).expect("could not find");
        
        let theme_settings = StrTileFillReplace {
            
        }

        theme.print_board(&mut_vars.game.board); 
        
        Ok(None)
    }
}

struct HelpCommand;
impl Command for HelpCommand {
    fn name(&self) -> &'static str { "help" }
    fn about(&self) -> &'static str { "Give help for a command" }
    fn usage(&self) -> Option<&'static str> { Some("[command]") }

    fn run(
        &self,
        immut_vars: &ImmutProgVars,
        _: &mut MutProgVars,
        args: &CommandLineArguments
    ) -> CommandResult {
        use clap::Parser;
        #[derive(Parser)]
        struct HelpCommandArgs {
            command: String,
        }

        let command = args.try_parse_to::<HelpCommandArgs>()?.command;
        let var_command = immut_vars.commands.find(&command);
        match var_command {
            Some(found) => {
                println!("{}: {}", "About".blue(), found.about());
                Ok(None)
            }
            None => Err(Some(
                        format!("Command \"{}\" does not exist, therefore there is no about for it", command)
                        .into())
                    ),
        }
    }
}

struct EchoCommand;
impl Command for EchoCommand {
    fn name(&self) -> &'static str { "echo" }
    fn about(&self) -> &'static str { "Prints something according to the single argument passed" }
    fn usage(&self) -> Option<&'static str> { Some("$[variable]") }
    fn run(
        &self,
        _: &ImmutProgVars,
        _: &mut MutProgVars,
        args: &CommandLineArguments
    ) -> CommandResult {
        use clap::Parser;
        #[derive(Parser)]
        struct VariablePassed {
            var: String,
        }

        let variable = args.try_parse_to::<VariablePassed>()?.var;
        Ok(Some(format!("Got variable: {}", variable).into()))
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
    fn run(
        &self,
        _: &ImmutProgVars,
        mut_vars: &mut MutProgVars,
        args: &CommandLineArguments
    ) -> CommandResult {
        let no_args_result = TakesNoArguments::error_if_supplied(args);
        if no_args_result.is_err() {
            return no_args_result;
        }
        
        mut_vars.is_running = false;
        Ok(Some("Bye bye!".into()))
    }
}
struct VersionCommand;
impl Command for VersionCommand {
    fn name(&self) -> &'static str { "version" }
    fn about(&self) -> &'static str { "Displays the current version of the program" }
    fn usage(&self) -> Option<&'static str> { None }
    fn run(
        &self,
        immut_vars: &ImmutProgVars,
        _: &mut MutProgVars,
        args: &CommandLineArguments
    ) -> CommandResult {
        let no_args_result = TakesNoArguments::error_if_supplied(args);
        if no_args_result.is_err() {
            return no_args_result;
        }

        println!(
            "{} {}: {}",
            immut_vars.program_name.to_string().bold(),
            "version".bold(),
            immut_vars.version
        );

        Ok(None)
    }
}

struct ImmutProgVars<'a> {
    version: NonEmptyString,
    program_name: NonEmptyString,
    commands: &'a ProgramCommands,
}

use crate::config::Config;
struct MutProgVars {
    config: Config,
    game: Game,
    is_running: bool,
}

struct ProgramCommands(Vec<Box<dyn Command>>);
impl ProgramCommands {
    fn find(&self, name: &str) -> Option<&Box<dyn Command>> {
        self.0.iter().find( |cmd|
            cmd.name() == name
        )
    }

    fn run<'a>(
        &'a self,
        immut_vars: &ImmutProgVars,
        mut_vars: &mut MutProgVars,
        input: &CommandLineArguments
    ) -> CommandResult {
        match self.find(&input.to_vec()[0]) {
            Some(cmd) => cmd.run(immut_vars, mut_vars, input),
            None => Err(Some(format!("Command \"{}\" does not exist", input.to_vec()[0]).into())),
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

fn get_line_and_run(immut_vars: &ImmutProgVars, mut_vars: &mut MutProgVars) -> CommandResult {
    let line = input::LineGot::new();

    match line {
        Ok(got) => {
            let line_as_string = got.get();
            
            if line_as_string.chars().into_iter().all(|ch| ch.is_whitespace()) {
                return Ok(None);
            }
 
            let args = line_as_string.split_whitespace().collect::<Vec<_>>().into();
            immut_vars.commands.run(immut_vars, mut_vars, &args)
        },
        Err(error) => Err(Some(error.to_string().into())),
    }
}

static NON_EMPTY_STRING_ERROR: &str = "please provide a non empty string";

pub fn program_loop() {
    let immut_vars = ImmutProgVars {
        commands: &ProgramCommands::default(),
        version: NonEmptyString::from_str("0.1").expect(NON_EMPTY_STRING_ERROR),
        program_name: NonEmptyString::from_str("shess").expect(NON_EMPTY_STRING_ERROR),
    };

    let mut mut_vars = MutProgVars {
        game: Game::start_pos(),
        config: Config::default(),
        is_running: true,
    };

    while mut_vars.is_running {
        use colored::Colorize;
        print!("{} ", "$".green());
        use std::io;
        use std::io::Write;
        io::stdout().flush().expect("Could not flush output");

        let cmd_result = get_line_and_run(&immut_vars, &mut mut_vars);
        match cmd_result {
            Ok(ref ok) => match ok {
                Some(msg) => print!("{msg}"),
                None => {},
            },
            Err(ref err) => match err {
                Some(err) => print!("{err}"),
                None => {},
            }
        }
    }
}
