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
    use colored::Colorize;

    // Welcome message

    let welcome_msg = format!(
r#"    Welcome to {}
     ,-=o#######o=-,
    //             \\
    I|   |_   o    |I
    I|  (|    0    |I
    I|   |)  (-)   |I
    I|  -|  (---)  |I
    \\             //
     '-=o#######o=-'
     "#, r#"
.--- .   . ,---- .--- .---  .
\    |   | |     \    \    /#\
 \   |___| |__    \    \   \#/
  ;  |   | |       ;    ;   v
  ;  |   | |       ;    ;    
--   '   ' '---- --   --    0

The word \"Shess\" is a combination
of the words: \"chess\" and \"shell\"

The shess project is similar to that of the
gnuchess project except it is made in Rust
and uses linux-like commands:
eg.: `mv <pos-x> <pos-y> <mov-x> <mov-y>`
 - `pos` is the position from a place in the board
 - `mov` is the diference from the place moving form
   to the position moving to

Use `help <command>` to get text about a command
     "#.blue().bold());

    println!("{}", welcome_msg);

    use command::program_loop;
    program_loop();
}
