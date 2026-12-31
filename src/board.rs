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

pub mod position {
    struct OutOfBoundsBoardPos;

    impl ToString for OutOfBoundsBoardPos {
        fn to_string(&self) -> String {
            "Could not create a board position because it is out of bounds".to_string()
        }
    }

    use crate::vec2::Vec2;
    #[derive(PartialEq, Debug, Clone, Copy)]
    pub struct BoardPosition(Vec2<usize>);

    impl BoardPosition {
        pub fn as_vec2(&self) -> Vec2<usize> {
            self.0
        }
    }

    impl TryFrom<Vec2<usize>> for BoardPosition {
        type Error = OutOfBoundsBoardPos;
        fn try_from(value: Vec2<usize>) -> Result<Self, Self::Error> {
            if value.is_in_board_bounds() {
                Err(OutOfBoundsBoardPos)
            } else {
                Ok(Self(value))
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Board {
    data: [[BoardSpace; 8]; 8],
}

use position::BoardPosition;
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

    pub fn at(&self, pos: BoardPosition) -> &BoardSpace {
        return &self.data[pos.as_vec2().y as usize][pos.as_vec2().x as usize];
    }

    pub fn at_mut(&mut self, pos: BoardPosition) -> &mut BoardSpace {
        return &mut self.data[pos.as_vec2().y as usize][pos.as_vec2().x as usize];
    }

    pub fn flip_ver(&mut self) {
        for y in 0..4 {
            for x in 0..8 {
                let pos = Vec2::<usize>{x,y};
                *self.at_mut(pos) = *self.at(pos.invert_board_y().try_into().unwrap());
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
