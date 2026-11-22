struct StrTile<'a> {
    data: &'a [&'static str],
}

enum PieceToTileType<'a> {
    NoFill([StrTile<'a>; 12]),
    WithFill {
        data: [StrTile<'a>; 6],
        fill_char: Option<char>
    },
}

struct BoardTheme<'a> {
    name: &'static str,
    piece_to_tile: PieceToTileType<'a>,
}

static ALL_BOARD_THEMES: [BoardTheme; 4] = [
    BoardTheme {
        name: "1char",
        piece_to_tile: PieceToTileType::NoFill([
            StrTile { data: &["p"] }, StrTile { data: &["n"] },
            StrTile { data: &["b"] }, StrTile { data: &["r"] },
            StrTile { data: &["q"] }, StrTile { data: &["k"] },
            StrTile { data: &["P"] }, StrTile { data: &["N"] },
            StrTile { data: &["B"] }, StrTile { data: &["R"] },
            StrTile { data: &["Q"] }, StrTile { data: &["K"] },
        ]),
    },

    BoardTheme {
        name: "2chars",
        piece_to_tile: PieceToTileType::NoFill([
            StrTile { data: &["wp"] }, StrTile { data: &["wn"] },
            StrTile { data: &["wb"] }, StrTile { data: &["wr"] },
            StrTile { data: &["wq"] }, StrTile { data: &["wk"] },
            StrTile { data: &["bp"] }, StrTile { data: &["bn"] },
            StrTile { data: &["bb"] }, StrTile { data: &["br"] },
            StrTile { data: &["bq"] }, StrTile { data: &["bk"] },
        ]),
    },

    BoardTheme {
        name: "emoji",
        piece_to_tile: PieceToTileType::NoFill([
            StrTile { data: &["\u{265F}"] }, StrTile { data: &["\u{265E}"] },
            StrTile { data: &["\u{265D}"] }, StrTile { data: &["\u{265C}"] },
            StrTile { data: &["\u{265B}"] }, StrTile { data: &["\u{265A}"] },
            StrTile { data: &["\u{2659}"] }, StrTile { data: &["\u{2658}"] },
            StrTile { data: &["\u{2657}"] }, StrTile { data: &["\u{2656}"] },
            StrTile { data: &["\u{2655}"] }, StrTile { data: &["\u{2654}"] },
        ]),
    },

    BoardTheme {
        name: "good",
        piece_to_tile: PieceToTileType::WithFill{
            data: [
                StrTile {data: &[
                    "  O  ",
                    " (f) ",
                    " (f) ",
                    "(fff)",
                ]},

                StrTile {data: &[
                    " __^ ",
                    "/o##\\",
                    "%\\##|",
                     "(##)",
                     "(ff)",
                ]},

                StrTile {data: &[
                    "  0  ",
                    " /f\\ ",
                    " |f| ",
                    "(fff)",
                ]},

                StrTile {data: &[
                    "U U U",
                    "(fff)",
                    " |f| ",
                    "[fff]",
                ]},

                StrTile {data: &[
                    "o O o",
                   "\\fff/",
                    " |f| ",
                    "(fff)",
                ]},

                StrTile {data: &[
                    " _+_ ",
                    "(fff)",
                    " |f| ",
                    "(fff)",
                ]},
            ],
            fill_char: Some('f'),
        },
    },
];

impl BoardTheme<'_> {
    // pub fn find() -> &BoardTheme {
    //     ()
    // }
}
