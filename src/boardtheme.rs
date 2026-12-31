#[derive(Copy, Clone)]
struct StrTileFillArgs {
    width: usize,
    height: usize,
    fill: char,
}

use array2d::Array2D;

mod tile {
    use array2d::Array2D;
    #[derive(Clone, Debug)]
    pub struct StrTile(Array2D<char>);

    use super::{StrTileFillArgs, CharFillReplace};

    impl From<Array2D<char>> for StrTile {
        fn from(value: Array2D<char>) -> Self {
            assert!(value.num_rows() > 0);
            assert!(value.num_columns() > 0);
            Self(value)
        }
    }

    impl From<&Vec<String>> for StrTile {
        fn from(value: &Vec<String>) -> Self {
            assert!(value.len() > 0);

            for line in value {
                assert!(line.len() > 0);
            }

            Self(
                Array2D::<char>::from_rows(
                    &value.iter().map(|s|
                        s.chars().collect::<Vec<char>>()
                    ).collect::<Vec<Vec<char>>>())
                .expect("Could not make the StrTile")
            )
        }
    }

    impl StrTile {
        pub fn get_row(&self, index: usize) -> String {
            self.0.as_rows()[index].iter().collect::<String>()
        }

        pub fn get(&self) -> Array2D<char> {
            self.0.clone()
        }

        pub fn replaced_fill(&self, fill_char: char, to_char: char) -> Self {
            Self(
                Array2D::from_rows(
                    &self.0.as_rows()
                            .iter()
                            .map(|arr|
                                arr.iter().map(|ch| if *ch == fill_char {
                                    to_char
                                } else {
                                    *ch
                                }).collect()
                            ).collect::<Vec<Vec<char>>>()
                    ).expect("Could not replace fill")
                )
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

use std::str::FromStr;

use crate::piece::{Piece, PieceType, PieceColour};

use std::collections::HashMap;
#[derive(Clone, Debug)]
enum PieceToTileType {
    NoFill(HashMap<Piece, StrTile>),
    WithFill {
        map: HashMap<PieceType, StrTile>,
        fill_char: Option<char>
    },
}

use crate::board::BoardSpace;
impl PieceToTileType {
    fn map_to_tile(&self, space: BoardSpace, tile_fill_replace: StrTileFillReplace) -> StrTile {
        if space.is_blank() {
            return StrTile::from(Array2D::<char>::filled_with(
                tile_fill_replace.blank.fill,
                tile_fill_replace.blank.width,
                tile_fill_replace.blank.height,
            ));
        }

        let piece = space.as_piece();
        match self {
            PieceToTileType::NoFill(map) => map.key(piece),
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
pub struct StrTileFillReplace {
    pub blank: StrTileFillArgs,
    pub white: Option<CharFillReplace>,
    pub black: Option<CharFillReplace>,
}

pub mod theme {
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

        pub fn print_board(&self, board: &Board, settings: StrTileFillReplace) {
            board.loop_all_spaces(|space| {
                let tile = self.tile_for(space, settings);
                
                for i in 0..tile.num_lines() {
                    println!("{}", tile.get_row(i));
                }
            });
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
