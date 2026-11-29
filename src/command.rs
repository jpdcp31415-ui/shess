use std::io;
use crate::AllCmdArgs;
use crate::game::Game;
use crate::vec2::Vec2;

pub fn get_line() -> Option<String> {
    let mut buffer = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut buffer).ok()?;
    Some(buffer)
}

use crate::board::Board;
use crate::boardtheme::BoardTheme;
use crate::moverules::InputtedMove;
enum TakesNoArgsWSettingsFunc {
    BoardAndTheme(fn(&Board, &BoardTheme) -> Result<(), String>),
}

impl TakesNoArgsWSettingsFunc {
    fn run(&self, all_cmd_args: AllCmdArgs, name: &str, input: &str) -> Result<(), String> {
        let binding = &all_cmd_args.config.borrow().board_theme;
        let board_theme = BoardTheme::find(binding);
        if board_theme.is_none() {
            return Err("Could not find board theme that was set".to_string());
        }

        let board_theme = board_theme.unwrap();
        match self {
            TakesNoArgsWSettingsFunc::BoardAndTheme(func) => func(
                &all_cmd_args.game.borrow().board,
                board_theme
            ),
        }
    }
}

enum TakesArgsWSettingsFunc {
    ModifyGame(fn(&mut Game, &CmdRunArgs) -> Result<(), String>),
}

impl TakesArgsWSettingsFunc {
    fn run(&self, args: &CmdRunArgs, all_cmd_args: AllCmdArgs, name: &str, input: &str) -> Result<(), String> {
        match self {
            TakesArgsWSettingsFunc::ModifyGame(func) => func(&mut all_cmd_args.game.borrow_mut(), args),
        }
    }
}

// func: the function to call the command
// format: the format that the command uses for getting the args from the input
// command_use: used for explaning what the command is for.
// usage_help: what each format type means

enum CmdRunType {
    TakesNoArgs {
        func: fn(),
    },
    TakesArgs {
        format: &'static str,
        func: fn(&CmdRunArgs) -> Result<(), String>,
        usage_help: Option<&'static str>,
    },
    TakesNoArgsWSettings {
        format: &'static str,
        func: TakesNoArgsWSettingsFunc,
        usage_help: Option<&'static str>,
    },
    TakesArgsWSettings {
        format: &'static str,
        func: TakesArgsWSettingsFunc,
        usage_help: Option<&'static str>,
    },
}

struct CmdUsage {
    format: &'static str,
    text: &'static str,
}

struct Command<'a> {
    name: &'static str,
    run: &'a [CmdRunType],
    help_text: &'static str,
}

struct CmdRunArgs<'a> {
    usage: &'a str,
    input: &'a str,
}

use sscanf::sscanf;
fn move_cmd(game: &mut Game, args: &CmdRunArgs) -> Result<(), String> {
    let input = sscanf!(args.usage, "{i32} {i32} {i32} {i32}");
    if input.is_none() {
        return Err("Could not get some of the args".to_string());
    }
    let input = input.unwrap();

    let input_mov = InputtedMove {
        from_pos: Vec2 { x: input.0, y: input.1 },
        to_pos: Vec2 { x: input.0, y: input.1 } + Vec2 { x: input.2, y: input.3 },
    };

    let res = input_mov.try_to_valid(game);
    if res.is_err() {
        return res.err().unwrap().mov_err().to_string();
    }
    
    Ok(())
}

static ALL_CMDS: [Command; 2] = [
    Command {
        name: "mv",
        run: &[CmdRunType::TakesArgsWSettings{
            format: "{i32} {i32} {i32} {i32}",
            func: TakesArgsWSettingsFunc::ModifyGame(move_cmd),
            usage_help: Some("[from-x] [from-y] [to-x] [to-y]"),
        }],
        help_text: "A command for moving pieces around",
    },
    Command {
        name: "help",
        run: &[CmdRunType::TakesArgs {
            format: "{String}",
            func: move_cmd,
            usage_help: Some("[command]"),
        }],
        help_text: "Give help for a command",
    },
];

impl Command<'_> {
    fn find(name: &str) -> Option<&Self> {
        ALL_CMDS.iter().find(|cmd| cmd.name == name)
    }

    fn run(name: &str, all_cmd_args: &AllCmdArgs, input: &str) -> Result<(), String> {
        let command = Self::find(name);

        if command.is_none() {
            return Err(format!("No command {name} found"));
        }

        for poss_run in command.expect("Could not find command even after checking").run {
            match poss_run {
                CmdRunType::TakesNoArgs { func } =>
                    if input.is_empty() {
                        func();
                    }
                CmdRunType::TakesArgs { format, func, usage_help } => {
                    let res = func(&CmdRunArgs {
                        input,
                        usage: format,
                    });
                    match res {
                        Err(error_msg) => println!("Error: {error_msg}"),
                        _ => (),
                    };
                },
                CmdRunType::TakesNoArgsWSettings(..) => poss_run.run(),
                CmdRunType::TakesArgsWSettings(..) => poss_run.run(),
            }
        }

        return Err(format!("No command {name} found"));
    }
}
