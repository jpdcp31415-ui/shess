#[derive(Copy, Clone)]
struct StrTileFillArgs {
    width: usize,
    height: usize,
    fill: char,
}

mod tile {
    #[derive(Clone, Debug)]
    pub struct StrTile {
        data: Vec<String>,
    }

    use super::{StrTileFillArgs, CharFillReplace};
    impl StrTile {
        pub fn from(data: &Vec<String>) -> Self {
            assert!(data.len() > 0);

            let line_len = data[0].chars().count();
            for line in data {
                assert!(line.len() > 0);
                if line.chars().count() != line_len {
                    panic!("Cannot have a StrTile with different lengths, {}: {} != {}: {}", data.first().unwrap(), line_len, line, line.len());
                }
            }

            Self {
                data: data.clone(),
            }
        }

        pub fn get_row(&self, index: usize) -> String {
            self.data[index].clone()
        }

        pub fn filled_with(args: StrTileFillArgs) -> Self {
            let mut data: Vec<String> = vec![];
            for _ in 0..args.height {
                let _ = data.push_mut(args.fill.to_string().repeat(args.width));
            }
            StrTile { data }
        }

        pub fn num_columns(&self) -> usize {
            self.data[0].chars().count()
        }

        pub fn num_lines(&self) -> usize {
            self.data.len()
        }

        pub fn replaced_fill(&self, fill_char: char, to_char: char) -> Self {
            let mut copy = self.clone();
            for row in copy.data.iter_mut() {
                *row = row.replace(fill_char, &to_char.to_string());
            }
            copy
        }

        pub fn replaced_fill_if_some(&self, fill_from_to: Option<CharFillReplace>) -> Self {
            match fill_from_to {
                Some(CharFillReplace { from_char, to_char }) => self.replaced_fill(from_char, to_char),
                None => self.clone(),
            }
        }
    }
}

use tile::StrTile;
#[derive(Clone, Debug)]
struct Map12ToStrTile {
            /*  white  *//*  black  */
    pawn:   (StrTile, StrTile),
    knight: (StrTile, StrTile),
    bishop: (StrTile, StrTile),
    rook:   (StrTile, StrTile),
    queen:  (StrTile, StrTile),
    king:   (StrTile, StrTile),
}

use std::str::FromStr;

use crate::piece::{Piece, PieceColour};
impl Map12ToStrTile {
    fn map_to_tile(&self, piece: Piece) -> StrTile {
        use crate::piece::{PieceColour, PieceType};
        match piece {
            Piece { colour: PieceColour::White, piece_type: PieceType::Pawn   } => self.pawn.0.clone(),
            Piece { colour: PieceColour::White, piece_type: PieceType::Knight } => self.knight.0.clone(),
            Piece { colour: PieceColour::White, piece_type: PieceType::Bishop } => self.bishop.0.clone(),
            Piece { colour: PieceColour::White, piece_type: PieceType::Rook   } => self.rook.0.clone(),
            Piece { colour: PieceColour::White, piece_type: PieceType::Queen  } => self.queen.0.clone(),
            Piece { colour: PieceColour::White, piece_type: PieceType::King   } => self.king.0.clone(),

            Piece { colour: PieceColour::Black, piece_type: PieceType::Pawn   } => self.pawn.1.clone(),
            Piece { colour: PieceColour::Black, piece_type: PieceType::Knight } => self.knight.1.clone(),
            Piece { colour: PieceColour::Black, piece_type: PieceType::Bishop } => self.bishop.1.clone(),
            Piece { colour: PieceColour::Black, piece_type: PieceType::Rook   } => self.rook.1.clone(),
            Piece { colour: PieceColour::Black, piece_type: PieceType::Queen  } => self.queen.1.clone(),
            Piece { colour: PieceColour::Black, piece_type: PieceType::King   } => self.king.1.clone(),
        }
    }
}

#[derive(Clone, Debug)]
struct Map6ToStrTile {
    pawn:   StrTile,
    knight: StrTile,
    bishop: StrTile,
    rook:   StrTile,
    queen:  StrTile,
    king:   StrTile,
}

impl Map6ToStrTile {
    fn map_to_tile(&self, piece: Piece, fill_from_to: Option<CharFillReplace>) -> StrTile {
        use crate::piece::PieceType;
        match piece {
            Piece { piece_type: PieceType::Pawn,   .. } => self.pawn.replaced_fill_if_some(fill_from_to),
            Piece { piece_type: PieceType::Knight, .. } => self.knight.replaced_fill_if_some(fill_from_to),
            Piece { piece_type: PieceType::Bishop, .. } => self.bishop.replaced_fill_if_some(fill_from_to),
            Piece { piece_type: PieceType::Rook,   .. } => self.rook.replaced_fill_if_some(fill_from_to),
            Piece { piece_type: PieceType::Queen,  .. } => self.queen.replaced_fill_if_some(fill_from_to),
            Piece { piece_type: PieceType::King,   .. } => self.king.replaced_fill_if_some(fill_from_to),
        }
    }
}

#[derive(Clone, Debug)]
enum PieceToTileType {
    NoFill(Map12ToStrTile),
    WithFill {
        map: Map6ToStrTile,
        fill_char: Option<char>
    },
}

use crate::board::BoardSpace;
impl PieceToTileType {
    fn map_to_tile(&self, space: BoardSpace, tile_fill_replace: StrTileFillReplace) -> StrTile {
        if space.is_blank() {
            return StrTile::filled_with(tile_fill_replace.blank);
        }

        let piece = space.as_piece();
        match self {
            PieceToTileType::NoFill(map) => map.map_to_tile(piece),
            PieceToTileType::WithFill { map, fill_char } if piece.colour == PieceColour::White =>
                map.map_to_tile(piece, tile_fill_replace.white),
            PieceToTileType::WithFill { map, fill_char } if piece.colour == PieceColour::Black =>
                map.map_to_tile(piece, tile_fill_replace.black),
            _ => unreachable!(),
        }
    }
}

#[derive(Copy, Clone)]
struct CharFillReplace {
    from_char: char,
    to_char: char,
}

#[derive(Copy, Clone)]
struct StrTileFillReplace {
    blank: StrTileFillArgs,
    white: Option<CharFillReplace>,
    black: Option<CharFillReplace>,
}

mod theme {
    use string_types::IdentifierStr;
    use super::PieceToTileType;
    #[derive(Clone, Debug)]
    pub struct BoardTheme {
        name: IdentifierStr,
        piece_to_tile: PieceToTileType,
    }

    use crate::board::{Board, BoardSpace};
    use super::{StrTile, StrTileFillReplace};
    impl BoardTheme {
        pub fn new(name: IdentifierStr, piece_to_tile: PieceToTileType) -> Self {
            // add the same columns and lines condition
            Self { name, piece_to_tile }
        }

        pub fn name(&self) -> IdentifierStr {
            self.name.clone()
        }

        pub fn print_board(&self, board: &Board) {
        }

        pub fn tile_for(&self, space: BoardSpace, theme_settings: StrTileFillReplace) -> StrTile {
            self.piece_to_tile.map_to_tile(space, theme_settings)
        }
    }
}

pub struct AllBoardThemes;

use string_types::IdentifierStr;
use theme::BoardTheme;
impl AllBoardThemes {
    pub fn get() -> Vec<BoardTheme> {
        vec![
            BoardTheme::new(
                IdentifierStr::from_str("1char")
                    .expect("could not create board theme name because it is invalid"),
                PieceToTileType::NoFill(
                    Map12ToStrTile {
                        pawn:   (StrTile::from( &vec!["p".to_string()] ), StrTile::from( &vec!["P".to_string()] )),
                        knight: (StrTile::from( &vec!["n".to_string()] ), StrTile::from( &vec!["N".to_string()] )),
                        bishop: (StrTile::from( &vec!["b".to_string()] ), StrTile::from( &vec!["B".to_string()] )),
                        rook:   (StrTile::from( &vec!["r".to_string()] ), StrTile::from( &vec!["R".to_string()] )),
                        queen:  (StrTile::from( &vec!["q".to_string()] ), StrTile::from( &vec!["Q".to_string()] )),
                        king:   (StrTile::from( &vec!["k".to_string()] ), StrTile::from( &vec!["K".to_string()] )),
                    }
                ),
            ),

            BoardTheme::new(
                IdentifierStr::from_str("2chars")
                    .expect("could not create board theme name because it is not valid"),
                PieceToTileType::NoFill(
                    Map12ToStrTile {
                        pawn:   (StrTile::from( &vec!["wp".to_string()] ), StrTile::from( &vec!["bp".to_string()] )),
                        knight: (StrTile::from( &vec!["wn".to_string()] ), StrTile::from( &vec!["bn".to_string()] )),
                        bishop: (StrTile::from( &vec!["wb".to_string()] ), StrTile::from( &vec!["bb".to_string()] )),
                        rook:   (StrTile::from( &vec!["wr".to_string()] ), StrTile::from( &vec!["br".to_string()] )),
                        queen:  (StrTile::from( &vec!["wq".to_string()] ), StrTile::from( &vec!["bq".to_string()] )),
                        king:   (StrTile::from( &vec!["wk".to_string()] ), StrTile::from( &vec!["bk".to_string()] )),
                    }
                ),
            ),

            BoardTheme::new(
                IdentifierStr::from_str("emoji")
                    .expect("could not create board theme name because it is not valid"),
                PieceToTileType::NoFill(
                    Map12ToStrTile {
                        pawn:   (StrTile::from( &vec!["\u{265F}".to_string()] ), StrTile::from( &vec!["\u{2659}".to_string()] )),
                        knight: (StrTile::from( &vec!["\u{265E}".to_string()] ), StrTile::from( &vec!["\u{2658}".to_string()] )),
                        bishop: (StrTile::from( &vec!["\u{265D}".to_string()] ), StrTile::from( &vec!["\u{2657}".to_string()] )),
                        rook:   (StrTile::from( &vec!["\u{265C}".to_string()] ), StrTile::from( &vec!["\u{2656}".to_string()] )),
                        queen:  (StrTile::from( &vec!["\u{265B}".to_string()] ), StrTile::from( &vec!["\u{2655}".to_string()] )),
                        king:   (StrTile::from( &vec!["\u{265A}".to_string()] ), StrTile::from( &vec!["\u{2654}".to_string()] )),
                    }
                )
            ),

            BoardTheme::new(
                IdentifierStr::from_str("good")
                    .expect("could not create board theme name because it is not valid"),
                PieceToTileType::WithFill {
                    map: Map6ToStrTile {
                        pawn:
                            StrTile::from(&vec![
                                "  o  ".to_string(),
                                "  0  ".to_string(),
                                " (f) ".to_string(),
                                " (f) ".to_string(),
                                "(fff)".to_string(),
                            ]),

                        knight:
                            StrTile::from(&vec![
                                " __^ ".to_string(),
                              r#"/o##\"#.to_string(),
                              r#"%\##|"#.to_string(),
                                " (##)".to_string(),
                                " (ff)".to_string(),
                            ]),

                        bishop:
                            StrTile::from(&vec![
                                "  0  ".to_string(),
                              r#" /f\ "#.to_string(),
                                " |f| ".to_string(),
                                " |f| ".to_string(),
                                "(fff)".to_string(),
                            ]),

                        rook:
                            StrTile::from(&vec![
                                "U U U".to_string(),
                                "(fff)".to_string(),
                                " |f| ".to_string(),
                                " |f| ".to_string(),
                                "[fff]".to_string(),
                            ]),

                        queen:
                            StrTile::from(&vec![
                                "o O o".to_string(),
                              r#"\fff/"#.to_string(),
                                " |f| ".to_string(),
                                " |f| ".to_string(),
                                "(fff)".to_string(),
                            ]),

                        king:
                            StrTile::from(&vec![
                                " _+_ ".to_string(),
                                "( | )".to_string(),
                                " *f* ".to_string(),
                                " |f| ".to_string(),
                                "(fff)".to_string(),
                            ]),
                    },
                    fill_char: Some('f'),
                },
            ),
        ]
    }

    pub fn find(name: IdentifierStr) -> Option<BoardTheme> {
        Self::get().iter().find(|theme| theme.name() == name).map(|t| t.clone())
    }
}
