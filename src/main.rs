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

fn main() {
    use game::Game;
    let mut curr_game = Game::start_pos();

    use command::get_line;
    let input = get_line();
    
    println!("You inputted: {}", input.unwrap());
}
