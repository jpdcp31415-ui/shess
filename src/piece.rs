use crate::vec2::Vec2;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum PieceColour {
    White,
    Black,
}

impl PieceColour {
    pub fn opposite(&self) -> Self {
        match self {
            PieceColour::White => PieceColour::Black,
            PieceColour::Black => PieceColour::White,
        }
    }
}

use strum::EnumIter;
#[derive(Debug, Copy, Clone, PartialEq, EnumIter)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

use move_vec::MoveVector;
use move_direc::MoveDirection;
#[derive(PartialEq, Copy, Clone, Debug)]
pub enum PieceMove {
    Vector(MoveVector),
    Direction(MoveDirection),
}

impl PieceMove {
    pub fn total_vec(&self) -> Vec2<i32> {
        match self {
            PieceMove::Vector(mov) => *mov,
            PieceMove::Direction(mov, steps) => *mov * steps.unwrap().try_into().unwrap(),
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub enum PieceSpecificErr {
    PawnCannotMoveDiag,
    PawnIsNotInStartingPosition,
    PawnCannotAttackInFront,
    RookHasMovedBefore,
    PiecesInWayOfMove,
}

impl ToString for PieceSpecificErr {
    fn to_string(&self) -> String {
        match self {
            PieceSpecificErr::PawnCannotMoveDiag 
                => "Pawn cannot move diagonally because there is not piece to attack there".to_string(),
            PieceSpecificErr::PawnIsNotInStartingPosition => "Pawn cannot move 2 spaces forward because it has moved before".to_string(),
            PieceSpecificErr::PawnCannotAttackInFront => "Pawn cannot attack the pieces that are is in front of it".to_string(),
            PieceSpecificErr::RookHasMovedBefore => "Cannot castle because rook has moved before".to_string(),
            PieceSpecificErr::PiecesInWayOfMove => "There are pieces is way of your move".to_string(),
        }
    }
}

pub mod move_vec {
    #[derive(Debug)]
    struct TooBigMoveVector;

    impl ToString for TooBigMoveVector {
        fn to_string(&self) -> String {
            "Could not create vector because of not being a possible size in a chess game".to_string()
        }
    }

    use crate::vec2::Vec2;
    #[derive(PartialEq, Debug, Clone, Copy)]
    pub struct MoveVector(Vec2<i32>);
    impl TryFrom<Vec2<i32>> for MoveVector {
        type Error = TooBigMoveVector;
        fn try_from(value: Vec2<i32>) -> Result<Self, Self::Error> {
            if value.x >= 1 && value.x < 8 && value.y >= 1 && value.y < 8 {
                Err(TooBigMoveVector)
            } else {
                Ok(Self(value))
            }
        }
    }
}

mod move_direc {
    use crate::vec2::Vec2;

    #[derive(PartialEq, Copy, Clone, Debug)]
    pub enum MoveDirection {
        Up,
        Down,
        Left,
        Right,
        TopLeft,
        TopRight,
        BottomLeft,
        BottomRight,
    }

    impl MoveDirection {
        fn to_vec2(&self) -> Vec2<i32> {
            match self {
                MoveDirection::Up       => Vec2 { x:  0, y: -1 },
                MoveDirection::Down     => Vec2 { x:  0, y:  1 },
                MoveDirection::Left     => Vec2 { x: -1, y:  0 },
                MoveDirection::Right    => Vec2 { x:  1, y:  0 },
                MoveDirection::TopLeft      => Vec2 { x: -1, y: -1 },
                MoveDirection::TopRight     => Vec2 { x:  1, y: -1 },
                MoveDirection::BottomLeft   => Vec2 { x: -1, y:  1 },
                MoveDirection::BottomRight  => Vec2 { x:  1, y:  1 },
            }
        }
    }
}

static POSITION_CREATE_ERROR: &str = "Could not create position";

impl PieceType {
    pub fn moves(&self) -> Vec<PieceMove> {
        match self {
            PieceType::Pawn => vec![
                PieceMove::Vector(Vec2 {x:  0, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  0, y: -2}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -1, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  1, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
            ],

            PieceType::Knight => vec![
                PieceMove::Vector(Vec2 {x:  1, y:  2}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  2, y:  1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  2, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  1, y: -2}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -1, y: -2}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -2, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -2, y:  1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -1, y:  2}.try_into().expect(POSITION_CREATE_ERROR)),
            ],

            PieceType::Bishop => vec![
                PieceMove::Direction(MoveDirection::TopLeft),
                PieceMove::Direction(MoveDirection::TopRight),
                PieceMove::Direction(MoveDirection::BottomLeft),
                PieceMove::Direction(MoveDirection::BottomRight),
            ],

            PieceType::Rook => vec![
                PieceMove::Direction(MoveDirection::Up),
                PieceMove::Direction(MoveDirection::Down),
                PieceMove::Direction(MoveDirection::Left),
                PieceMove::Direction(MoveDirection::Right),
            ],

            PieceType::Queen => vec![
                PieceMove::Direction(MoveDirection::TopLeft),
                PieceMove::Direction(MoveDirection::TopRight),
                PieceMove::Direction(MoveDirection::BottomLeft),
                PieceMove::Direction(MoveDirection::BottomRight),
                PieceMove::Direction(MoveDirection::Up),
                PieceMove::Direction(MoveDirection::Down),
                PieceMove::Direction(MoveDirection::Left),
                PieceMove::Direction(MoveDirection::Right),
            ],

            PieceType::King => vec![
                PieceMove::Vector(Vec2 {x:  0, y:  1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  1, y:  0}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  0, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -1, y:  0}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  1, y:  1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  1, y:  1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x:  1, y: -1}.try_into().expect(POSITION_CREATE_ERROR)),
                PieceMove::Vector(Vec2 {x: -1, y:  1}.try_into().expect(POSITION_CREATE_ERROR)),
            ],
        }
    }

    pub fn has_move(&self, mov: Vec2<i32>) -> bool {
        self.moves().iter().find(|m|
            match m {
                PieceMove::Vector(v)       => mov == *v,
                PieceMove::Direction(d, s) => mov == *d * s.unwrap() as i32,
            }
        ).is_some()
    }

    pub fn is_mult_step(&self) -> bool {
        match self.moves()[0] {
            PieceMove::Direction(..) => true,
            PieceMove::Vector(..)    => false,
        }
    }

    pub fn any_moves<T>(&self, func: T) -> bool
    where
        T: Fn(Vec2<i32>) -> bool
    {
        for mv in self.moves() {
            match mv {
                PieceMove::Vector(v) if func(v) => { return true; },
                PieceMove::Direction(d, None) =>
                    for i in 1..8 {
                        if func(d * i) {
                            return true;
                        }
                    }
                PieceMove::Direction(_, Some(_)) => panic!("Please do not provide a steps number for the piece move array"),
                _ => (),
            }
        }
        false
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Piece {
    pub piece_type: PieceType,
    pub colour: PieceColour,
}
