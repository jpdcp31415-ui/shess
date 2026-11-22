use crate::piece::{Piece, PieceMove, PieceSpecificErr};
use crate::board::BoardSpace;
use crate::game::Game;
use crate::vec2::Vec2;

#[derive(Debug, Copy, Clone)]
pub enum MoveErr {
    FromPositionIsNotInBounds,
    MoverPieceIsBlankSpace,
    OppositeMovingPieceColour,
    PieceDoesNotHaveMove,
    ToPositionIsNotInBounds,

    PieceSpecificErr(PieceSpecificErr),

    MoveCausesCheck,
    CannotAttackYourOwnPieces,
    StillInCheckAfterMove,
}

impl ToString for MoveErr {
    fn to_string(&self) -> String {
        match self {
            MoveErr::FromPositionIsNotInBounds   => "Position moving from is out of bound of board".to_string(),
            MoveErr::MoverPieceIsBlankSpace      => "The piece moving is a blank space in the board".to_string(),
            MoveErr::OppositeMovingPieceColour   => "Cannot move using the opponent's piece".to_string(),
            MoveErr::PieceDoesNotHaveMove        => "This piece does not have that move".to_string(),
            MoveErr::ToPositionIsNotInBounds     => "The position that you want to move to is not in bounds".to_string(),

            // Piece Specific
            MoveErr::PieceSpecificErr(err) => err.to_string(),

            MoveErr::MoveCausesCheck             => "This move causes your king to be in check".to_string(),
            MoveErr::CannotAttackYourOwnPieces   => "You cannot attack your own pieces".to_string(),
            MoveErr::StillInCheckAfterMove       => "This move will not get you out of check".to_string(),
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct UncheckedMove {
    pub from_pos: Vec2<i32>,
    pub to_pos: Vec2<i32>,
}

impl UncheckedMove {
    pub fn from_pos(&self) -> Vec2<i32> {
        self.from_pos
    }

    pub fn to_pos(&self) -> Vec2<i32> {
        self.to_pos
    }

    pub fn move_vec(&self) -> Vec2<i32> {
        Vec2 {
            x: (self.to_pos().x - self.from_pos().x) as i32,
            y: (self.to_pos().y - self.from_pos().y) as i32,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct PartUncheckedMove {
    from_pos: Vec2<i32>,
    mover: Piece,
    to_pos: Vec2<i32>,
    attacked: BoardSpace,
}

impl PartUncheckedMove {
    pub fn mover(&self) -> Piece {
        self.mover
    }

    pub fn attacked(&self) -> BoardSpace {
        self.attacked
    }

    pub fn from_pos(&self) -> Vec2<i32> {
        self.from_pos
    }

    pub fn to_pos(&self) -> Vec2<i32> {
        self.to_pos
    }

    pub fn move_vec(&self) -> Vec2<i32> {
        Vec2 {
            x: (self.to_pos().x - self.from_pos().x) as i32,
            y: (self.to_pos().y - self.from_pos().y) as i32,
        }
    }

    fn as_piece_move(&self) -> PieceMove {
        *self.mover.piece_type.moves().iter().find(|m|
            match m {
                PieceMove::Vector(v) =>
                    self.to_pos - self.from_pos == *v,
                PieceMove::Direction(d, s) =>
                    self.to_pos - self.from_pos == *d * s
                    .expect("Do not give a value to the steps here") as i32,
            }
        ).expect("Could not make the move into a PieceMove")
    }

    pub fn is_clear(&self) -> bool {
        match self.as_piece_move() {
            PieceMove::Vector(..) => panic!("Cannot say if move is clear for a non multiple step piece"),
            PieceMove::Direction(direc, steps) => {
                for i in 1..steps
                    .expect("Please provide a valid value for as the steps for this move") {
                    let loop_move = direc * i as i32;
                    let mover_pos = self.from_pos();
                    let loop_piece = self.game().board().at(mover_pos + loop_move);

                    if !loop_piece.is_blank() {
                        return false;
                    }
                }

                true
            }
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct InvalidMove {
    from_pos: Vec2<i32>,
    to_pos: Vec2<i32>,
    move_err: MoveErr,
}

#[derive(Debug, Copy, Clone)]
pub struct ValidMove {
    from_pos: Vec2<i32>,
    mover: Piece,
    to_pos: Vec2<i32>,
    attacked: BoardSpace,
}

impl ValidMove {
    pub fn mover(&self) -> Piece {
        self.mover
    }

    pub fn attacked(&self) -> BoardSpace {
        self.attacked
    }

    pub fn from_pos(&self) -> Vec2<i32> {
        self.from_pos
    }

    pub fn to_pos(&self) -> Vec2<i32> {
        self.to_pos
    }

    pub fn move_vec(&self) -> Vec2<i32> {
        Vec2 {
            x: (self.to_pos().x - self.from_pos().x) as i32,
            y: (self.to_pos().y - self.from_pos().y) as i32,
        }
    }
}

