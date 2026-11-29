#![allow(clippy::all)]

mod board;
mod boardtheme;
mod piece;
mod vec2;
mod game;
mod moverules;
mod test;
mod command;
mod config;

use std::cell::RefCell;
use config::Config;
use game::Game;
pub struct AllCmdArgs {
    pub config: RefCell<Config>,
    pub game: RefCell<Game>,
}

fn main() {
    use game::Game;
    let mut curr_game = Game::start_pos();

    use command::get_line;
    let input = get_line();

    let all_cmd_args = AllCmdArgs {
        game: RefCell::new(Game::start_pos()),
        config: RefCell::new(Config::new()),
    };
    
    println!("You inputted: {}", input.unwrap());
}
