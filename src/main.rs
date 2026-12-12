#![allow(clippy::all)]
// #![deny(warnings)]
#![deny(clippy::redundant_clone)]
#![deny(clippy::unwrap_used)]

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
    use command::program_loop;
    program_loop();
    println!("Bye bye!");
}
