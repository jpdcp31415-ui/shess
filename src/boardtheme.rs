use crate::piece::{PieceColour, PieceType, Piece};

#[derive(Clone)]
struct StrTile<'a> {
    data: &'a [&'static str],
}

impl StrTile<'_> {
    fn replaced_fill(&self, fill_char: char) -> Self {
        self.data.iter().map(|row|
            col.chars().map(|ch|
                if fill_char == ch {
                    return fill_char;
                } else {
                    return ch;
                }
            )
        ).collect()
    }

    fn replaced_fill_if_some(&self, fill_char: Option<char>) -> Self {
        match fill_char {
            Some(fill) => self.replaced_fill(fill),
            None => self.clone(),
        }
    }
}

struct Map12ToStrTile<'a> {
            /*  white  *//*  black  */
    pawn:   (StrTile<'a>, StrTile<'a>),
    knight: (StrTile<'a>, StrTile<'a>),
    bishop: (StrTile<'a>, StrTile<'a>),
    rook:   (StrTile<'a>, StrTile<'a>),
    queen:  (StrTile<'a>, StrTile<'a>),
    king:   (StrTile<'a>, StrTile<'a>),
}

struct Map6ToStrTile<'a> {
    pawn:   StrTile<'a>,
    knight: StrTile<'a>,
    bishop: StrTile<'a>,
    rook:   StrTile<'a>,
    queen:  StrTile<'a>,
    king:   StrTile<'a>,
}

enum PieceToTileType<'a> {
    NoFill(Map12ToStrTile<'a>),
    WithFill {
        data: Map6ToStrTile<'a>,
        fill_char: Option<char>
    },
}

pub struct BoardTheme<'a> {
    name: &'static str,
    piece_to_tile: PieceToTileType<'a>,
}

static ALL_BOARD_THEMES: [BoardTheme; 4] = [
    BoardTheme {
        name: "1char",
        piece_to_tile: PieceToTileType::NoFill(
            Map12ToStrTile {
                pawn:   (StrTile { data: &["p"] }, StrTile { data: &["P"] }),
                knight: (StrTile { data: &["n"] }, StrTile { data: &["N"] }),
                bishop: (StrTile { data: &["b"] }, StrTile { data: &["B"] }),
                rook:   (StrTile { data: &["r"] }, StrTile { data: &["R"] }),
                queen:  (StrTile { data: &["q"] }, StrTile { data: &["Q"] }),
                king:   (StrTile { data: &["k"] }, StrTile { data: &["K"] }),
            }
        ),
    },

    BoardTheme {
        name: "2chars",
        piece_to_tile: PieceToTileType::NoFill(
            Map12ToStrTile {
                pawn:   (StrTile { data: &["wp"] }, StrTile { data: &["bp"] }),
                knight: (StrTile { data: &["wn"] }, StrTile { data: &["bn"] }),
                bishop: (StrTile { data: &["wb"] }, StrTile { data: &["bb"] }),
                rook:   (StrTile { data: &["wr"] }, StrTile { data: &["br"] }),
                queen:  (StrTile { data: &["wq"] }, StrTile { data: &["bq"] }),
                king:   (StrTile { data: &["wk"] }, StrTile { data: &["bk"] }),
            }
        ),
    },

    BoardTheme {
        name: "emoji",
        piece_to_tile: PieceToTileType::NoFill(
            Map12ToStrTile {
                pawn:   (StrTile { data: &["\u{265F}"] }, StrTile { data: &["\u{2659}"] }),
                knight: (StrTile { data: &["\u{265E}"] }, StrTile { data: &["\u{2658}"] }),
                bishop: (StrTile { data: &["\u{265D}"] }, StrTile { data: &["\u{2657}"] }),
                rook:   (StrTile { data: &["\u{265C}"] }, StrTile { data: &["\u{2656}"] }),
                queen:  (StrTile { data: &["\u{265B}"] }, StrTile { data: &["\u{2655}"] }),
                king:   (StrTile { data: &["\u{265A}"] }, StrTile { data: &["\u{2654}"] }),
            }
        )},

    BoardTheme {
        name: "good",
        piece_to_tile: PieceToTileType::WithFill{
            data: Map6ToStrTile {
                pawn:
                    StrTile {data: &[
                        "  O  ",
                        " (f) ",
                        " (f) ",
                        "(fff)",
                    ]},

                knight:
                    StrTile {data: &[
                        " __^ ",
                        "/o##\\",
                        "%\\##|",
                        "(##)",
                        "(ff)",
                    ]},

                bishop:
                    StrTile {data: &[
                        "  0  ",
                        " /f\\ ",
                        " |f| ",
                        "(fff)",
                    ]},

                rook:
                    StrTile {data: &[
                        "U U U",
                        "(fff)",
                        " |f| ",
                        "[fff]",
                    ]},

                queen:
                    StrTile {data: &[
                        "o O o",
                       "\\fff/",
                        " |f| ",
                        "(fff)",
                    ]},

                king:
                    StrTile {data: &[
                        " _+_ ",
                        "(fff)",
                        " |f| ",
                        "(fff)",
                    ]},
            },
            fill_char: Some('f'),
        },
    },
];

impl BoardTheme<'_> {
    pub fn find(name: &str) -> Option<&BoardTheme> {
        ALL_BOARD_THEMES.iter().find(|theme| theme.name == name)
    }

    pub fn tile_for(&self, piece: Piece) -> StrTile {
        match self.piece_to_tile {
            PieceToTileType::NoFill(map) =>
                match piece {
                    Piece { colour: PieceColour::White, piece_type: PieceType::Pawn } => map.pawn.0,
                },
            PieceToTileType::WithFill { data, fill_char } =>
                data
        }
    }
}
