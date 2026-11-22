use std::io;

pub fn get_line() -> Option<String> {
    let mut buffer = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut buffer).ok()?;
    Some(buffer)
}

struct CmdRunArgs<'a> {
    usage: &'a str,
    input: &'a str,
}

enum CmdFuncWithArgsType {

}

enum CmdRunType {
    TakesNoArgs(fn()),
    TakesArgs {
        format: &'static str,
        func: fn(&CmdRunArgs) -> Result<(), String>,
        usage_help: &'static str,
    },
    // Add variants for various config types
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

fn move_cmd(args: &CmdRunArgs) -> Result<(), String> {
    Ok(())
}

static ALL_CMDS: [Command; 2] = [
    Command {
        name: "mv",
        run: &[CmdRunType::TakesArgs {
            format: "{i32} {i32} {i32} {i32}",
            func: move_cmd,
            usage_help: "[from-x] [from-y] [to-x] [to-y]"
        }],
        help_text: "A command for moving pieces around",
    },
    Command {
        name: "help",
        run: &[CmdRunType::TakesArgs {
            format: "{String}",
            func: move_cmd,
            usage_help: "[command]"
        }],
        help_text: "Give help for a command",
    },
];

impl Command<'_> {
    fn find(name: &str) -> Option<&Command> {
        for i in 0..(ALL_CMDS.len()) {
            if ALL_CMDS[i].name == name {
                return Some(&ALL_CMDS[i]);
            }
        }
        None
    }

    fn run(name: &str, input: &str) -> Result<(), String> {
        let command = Self::find(name);

        if command.is_none() {
            return Err(format!("No command {name} found"));
        }

        for poss_run in command.expect("Could not find command even after checking").run {
            match poss_run {
                CmdRunType::TakesNoArgs(func) =>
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
            }
        }

        return Err(format!("No command {name} found"));
    }
}
