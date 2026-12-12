use crate::boardtheme::BoardTheme;
use crate::piece::{PieceColour, PieceType, Piece};
use crate::vec2::Vec2;

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum BoardSpace {
    Blank,
    Some(Piece),
}

impl BoardSpace {
    pub fn new() -> Self {
        Self::Blank
    }

    pub fn is_blank(&self) -> bool {
        *self == BoardSpace::Blank
    }

    pub fn as_piece(&self) -> Piece {
        match self {
            BoardSpace::Some(p) => *p,
            _ => panic!("Cannot get piece from blank space"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Board {
    data: [[BoardSpace; 8]; 8],
}

impl Board {
    pub fn new() -> Self {
        use std::array::repeat;
        Board {
            data: repeat(repeat(BoardSpace::Blank))
        }
    }

    pub fn start_pos() -> Self {
        use std::array::repeat;
        Board {
            data: [
                [
                    PieceType::Rook, PieceType::Knight, PieceType::Bishop, PieceType::King,
                    PieceType::Queen, PieceType::Bishop, PieceType::Knight, PieceType::Rook,
                ].map(|t| BoardSpace::Some( Piece {
                    colour: PieceColour::Black,
                    piece_type: t,
                })),

                repeat::<_, 8>(PieceType::Pawn).map(|t| BoardSpace::Some( Piece {
                    colour: PieceColour::Black,
                    piece_type: t,
                })),

                repeat::<_, 8>(BoardSpace::Blank),
                repeat::<_, 8>(BoardSpace::Blank),
                repeat::<_, 8>(BoardSpace::Blank),
                repeat::<_, 8>(BoardSpace::Blank),

                repeat::<_, 8>(PieceType::Pawn).map(|t| BoardSpace::Some( Piece {
                    colour: PieceColour::Black,
                    piece_type: t,
                })),

                [
                    PieceType::Rook, PieceType::Knight, PieceType::Bishop, PieceType::King,
                    PieceType::Queen, PieceType::Bishop, PieceType::Knight, PieceType::Rook,
                ].map(|t| BoardSpace::Some( Piece {
                    colour: PieceColour::Black,
                    piece_type: t,
                })),
            ]
        }
    }            

    pub fn at(&self, pos: Vec2<i32>) -> &BoardSpace {
        if pos.is_in_board_bounds() {
            return &self.data[pos.y as usize][pos.x as usize];
        }

        panic!("Cannot get BoardSpace out of bounds at: {{{}, {}}}", pos.x, pos.y);
    }

    pub fn at_mut(&mut self, pos: Vec2<i32>) -> &mut BoardSpace {
        if pos.is_in_board_bounds() {
            return &mut self.data[pos.y as usize][pos.x as usize];
        }

        panic!("Cannot get BoardSpace out of bounds at: {{{}, {}}}", pos.x, pos.y);
    }

    pub fn flip_ver(&mut self) {
        for y in 0..4 {
            for x in 0..8 {
                let pos = Vec2{x,y};
                *self.at_mut(pos) = *self.at(pos.invert_board_y());
            }
        }
    }

    pub fn king_pos(&self, col: PieceColour) -> Vec2::<i32> {
        for y in 0..8 {
            for x in 0..8 {
                let loop_space = self.at(Vec2{x,y});
                match loop_space {
                    BoardSpace::Some(Piece {piece_type: PieceType::King, ..})
                        if col == loop_space.as_piece().colour => return Vec2 {x, y},
                    _ => continue,
                }
            }
        }

        panic!("Could not find the king");
    }

    pub fn loop_all_spaces<T>(&self, func: T)
    where T: Fn(BoardSpace)
    {
        for row in self.data {
            for space in row {
                func(space);
            }
        }
    }
}
