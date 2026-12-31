use colored::customcolors::CustomColor;
use serde::Serialize;

#[derive(Copy, Debug, Clone, Serialize)]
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

#[derive(Clone, Debug, Serialize)]
pub struct Config {
    /* Output Settings */
    pub board_theme: String,
    pub board_colour: Colour,
    pub space_between_columns: bool,
    pub blank_fill_char: char,
    pub white_fill_char: char,
    pub black_fill_char: char,
    pub error_colour: Colour,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            board_theme: String::from("emoji"),
            board_colour: Colour { red: 255, green: 255, blue: 255 },
            space_between_columns: true,
            blank_fill_char: ' ',
            white_fill_char: '-',
            black_fill_char: '#',
            error_colour: Colour { red: 255, green: 255, blue: 255 },
        }
    }
}

impl ToString for Config {
    fn to_string(&self) -> String {
        toml::to_string(&self).unwrap()
    }
}
