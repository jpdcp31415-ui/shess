use std::cell::Cell;
use crate::boardtheme::BoardTheme;
use crate::game::Game;
use crate::config::Config;
use crate::vec2::Vec2;

trait Command {
    fn name(&self) -> &'static str;
    fn about(&self) -> &'static str;
    fn usage(&self) -> Option<&'static str>;
    fn run(&self, args: Cell<ProgramVariables>, input: Vec<&str>) -> Result<Option<String>, Option<String>>;
}

struct MoveCommand;
impl Command for MoveCommand {
    fn name(&self) -> &'static str { "mv" }
    fn about(&self) -> &'static str { "A command for moving pieces around" }
    fn usage(&self) -> Option<&'static str> { Some("[pos-x] [pos-y] [mov-x] [mov-y]") }

    fn run(&self, prog_vars: Cell<ProgramVariables>, input: Vec<&str>) -> Result<Option<String>, Option<String>> {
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
            return Err(err.as_str().map(ToString::to_string));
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

        let res = inputted_move.try_to_valid(&prog_vars.borrow().game);
        if res.is_err() {
            return Err(Some(res.err().unwrap().move_err().to_string()));
        }
        let res = res.ok().unwrap();

        let _ = prog_vars.borrow_mut().game.moves.push_mut(res);
        
        Ok(None)
    }
}

struct HelpCommand;
impl Command for HelpCommand {
    fn name(&self) -> &'static str { "help" }
    fn about(&self) -> &'static str { "Give help for a command" }
    fn usage(&self) -> Option<&'static str> { Some("[command]") }

    fn run(&self, prog_vars: Cell<ProgramVariables>, input: Vec<&str>) -> Result<Option<String>, Option<String>> {
        use clap::Parser;
        #[derive(Parser)]
        struct HelpCommandArgs {
            command: String,
        }
        
        let result = HelpCommandArgs::try_parse_from(input);

        if result.is_err() {
            let err = result.err().unwrap().kind();
            return Err(err.as_str().map(ToString::to_string));
        }

        let command = result.ok().unwrap().command;

        println!("Got command: {}", command);

        Ok(None)
    }
}

struct ExitCommand;
impl Command for ExitCommand {
    fn name(&self) -> &'static str { "exit" }
    fn about(&self) -> &'static str { "Exits the program" }
    fn usage(&self) -> Option<&'static str> { None }
    fn run(&self, args: Cell<ProgramVariables>, _: Vec<&str>) -> Result<Option<String>, Option<String>> {
        println!("IsRunning: {}", args.borrow().is_running);
        args.borrow_mut().is_running = false;
        Ok(None)
    }
}

struct ProgramCommands {
    data: Vec<Box<dyn Command>>,
}

impl ProgramCommands {
    fn find(&self, name: &str) -> Option<&Box<dyn Command>> {
        self.data.iter().find( |cmd|
            cmd.name() == name
        )
    }

    fn run(&self, prog_vars: Cell<ProgramVariables>, input: Vec<&str>) -> Result<Option<String>, Option<String>> {
        match self.find(input[0]) {
            Some(cmd) => cmd.run(prog_vars, input),
            None => Err(Some(format!("Command {} does not exist", input[0]))),
        }
    }
}

#[derive(Clone)]
struct ProgramVariables<'a> {
    config: Config,
    game: Game,
    commands: &'a ProgramCommands,
    board_themes: Vec<BoardTheme>,
    is_running: bool,
}

use std::io;
use std::io::Write;
fn get_line() -> Option<String> {
    let mut buffer = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut buffer).ok()?;
    Some(buffer)
}

pub fn program_loop() {
    let all_cmds = ProgramCommands {
        data: vec![
            Box::new(MoveCommand),
            Box::new(HelpCommand),
            Box::new(ExitCommand),
        ]
    };

    let all_prog_vars = Cell::new(
        ProgramVariables {
            game: Game::start_pos(),
            config: Config::new(),
            commands: &all_cmds,
            board_themes: BoardTheme::get_all(),
            is_running: true,
        }
    );

    while all_prog_vars.get() {
        use colored::Colorize;
        print!("{} ", "$".green());

        io::stdout().flush().expect("Could not flush output");

        let input = get_line();
        if input.is_none() {
            println!("{}: Could not get the arguments, try again", "Error".red());
        }

        let cmd_res = all_prog_vars.get().commands.run(all_prog_vars.clone(), input.unwrap().split_whitespace().collect());
        match cmd_res {
            Ok(opt_msg) => match opt_msg {
                Some(msg) => println!("Command message: {}", msg),
                None => (),
            },
            Err(opt_msg) => {
                print!("{}: ", "Error".red());
                match opt_msg {
                    Some(msg) => println!("{}", msg),
                    None => println!("There was an unknown error"),
                }
            },
        }
    }
}
