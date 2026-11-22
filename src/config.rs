use colored::customcolors::CustomColor;
use serde::Serialize;

#[derive(Serialize)]
struct Colour {
    red:   u8,
    green: u8,
    blue:  u8,
}

impl Colour {
    fn to_custom_color(&self) -> CustomColor {
        CustomColor {
            r: self.red,
            g: self.green,
            b: self.blue,
        }
    }
}

#[derive(Serialize)]
struct Config {
    board_theme: String,
    board_colour: Colour,
    space_between_columns: bool,
    blank_fill_char: char,
    white_fill_char: char,
    black_fill_char: char,
}

impl Config {
    fn to_string(&self) -> String {
        toml::to_string(&self).unwrap()
    }
}
