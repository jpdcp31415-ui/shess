use crate::piece::{Piece, PieceMove, PieceSpecificErr, PieceType};
use crate::board::BoardSpace;
use crate::game::Game;
use crate::vec2::Vec2;

use crate::piece::move_vec::MoveVector;
use crate::board::position::BoardPosition;

#[derive(Debug, Copy, Clone)]
pub struct InputtedMove {
    pub from_pos: BoardPosition,
    pub to_pos: BoardPosition,
}

#[derive(Debug, Copy, Clone)]
pub struct InCheckingMove {
    pub from_pos: BoardPosition,
    pub mover: Option<Piece>,
    pub to_pos: BoardPosition,
    pub attacked: Option<BoardSpace>,
}

impl InCheckingMove {
    fn move_vec(&self) -> MoveVector {
        MoveVector {
            x: (self.to_pos.x - self.from_pos.x) as i32,
            y: (self.to_pos.y - self.from_pos.y) as i32,
        }
    }

    fn to_invalid(&self, move_err: MoveErr) -> InvalidMove {
        InvalidMove {
            from_pos: self.from_pos,
            mover: self.mover,
            to_pos: self.to_pos,
            attacked: self.attacked,
            move_err,
        }
    }

    pub fn as_piece_move(&self) -> PieceMove {
        *self.mover.unwrap().piece_type.moves().iter().find(|m|
            match m {
                PieceMove::Vector(v)       => self.to_pos - self.from_pos == *v,
                PieceMove::Direction(d, s) => self.to_pos - self.from_pos == *d * s
                    .expect("Do not give a value to the steps here") as i32,
            }
        ).expect("Could not make the move into a PieceMove")
    }
}

impl PieceType {
    fn move_cond(&self) -> impl Fn(&Game, &InCheckingMove) -> Result<(), PieceSpecificErr> {
        match self {
            PieceType::Pawn   =>
                |game: &Game, mov: &InCheckingMove| {
                    let from_pos = mov.from_pos;
                    let attacked = mov.attacked.expect("Piece being attacked needs to be known");

                    match mov.move_vec() {
                        Vec2 {x: 0, y: -1} =>
                            if attacked.is_blank() {
                                Ok(())
                            } else {
                                Err(PieceSpecificErr::PawnCannotAttackInFront)
                            },
                        Vec2 {x: -1, y: -1} | Vec2 {x: 1, y: -1} =>
                            if !attacked.is_blank() {
                                Ok(())
                            } else {
                                Err(PieceSpecificErr::PawnCannotMoveDiag)
                            },
                        Vec2 {x: 0, y: -2} =>
                            /* Add error for not the pawn not being in the starting position and
                             * for "en passent" */
                            if !game.board.at(from_pos + Vec2 {x: 0, y: -1}).is_blank() {
                                Err(PieceSpecificErr::PiecesInWayOfMove)
                            } else if !attacked.is_blank() {
                                Err(PieceSpecificErr::PawnCannotAttackInFront)
                            } else {
                                Ok(())
                            }
                        _ => Ok(()),
                    }
                },

            PieceType::Knight =>
                |_: &Game, _: &InCheckingMove| {
                    Ok(())
                },

            PieceType::Bishop | PieceType::Rook | PieceType::Queen =>
                |game: &Game, mov: &InCheckingMove| {
                    if game.is_clear(mov) {
                        return Ok(());
                    } else {
                        return Err(PieceSpecificErr::PiecesInWayOfMove);
                    }
                },

            PieceType::King   =>
                |_: &Game, _: &InCheckingMove| {
                    todo!()
                },
        }
    }
}

impl Game {
    fn is_clear(&self, mov: &InCheckingMove) -> bool {
        match mov.as_piece_move() {
            PieceMove::Vector(..) => panic!("Cannot say if move is clear for a non multiple step piece"),
            PieceMove::Direction(direc, steps) => {
                for i in 1..steps
                    .expect("Please provide a valid value for as the steps for this move") {
                    let loop_move = direc * i as i32;
                    let mover_pos = mov.from_pos;
                    let loop_piece = self.board.at(mover_pos + loop_move);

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

impl InputtedMove {
    fn move_vec(&self) -> MoveVector {
        Vec2 {
            x: (self.to_pos.x - self.from_pos.x) as i32,
            y: (self.to_pos.y - self.from_pos.y) as i32,
        }
    }

    fn to_in_checking(&self) -> InCheckingMove {
        InCheckingMove {
            from_pos: self.from_pos,
            mover: None,
            to_pos: self.from_pos,
            attacked: None,
        }
    }

    pub fn try_to_valid(&self, game: &Game) -> Result<ValidMove, InvalidMove> {
        let mov = self.to_in_checking();

        if !mov.from_pos.is_in_board_bounds() {
            return Err(mov.to_invalid(MoveErr::FromPositionIsNotInBounds));
        }

        let mover_space = game.board.at(mov.from_pos);
        if mover_space.is_blank() {
            return Err(mov.to_invalid(MoveErr::MoverPieceIsBlankSpace));
        }

        if !mov.to_pos.is_in_board_bounds() {
            return Err(mov.to_invalid(MoveErr::ToPositionIsNotInBounds));
        }

        let mover = mover_space.as_piece();

        let new_mov = InCheckingMove {
            mover: Some(mover),
            ..mov
        };

        if game.player != Some(mover.colour) {
            return Err(new_mov.to_invalid(MoveErr::ToPositionIsNotInBounds));
        }

        let move_vec = new_mov.to_pos - new_mov.from_pos;
        if mover.piece_type.has_move(move_vec) {
            return Err(new_mov.to_invalid(MoveErr::PieceDoesNotHaveMove));
        }

        let poss_err = mover.piece_type.move_cond()(game, &new_mov);
        if poss_err.is_err() {
            return Err(
                new_mov.to_invalid(MoveErr::PieceSpecificErr(poss_err.err().unwrap()))
            );
        };

        // Add MoveCausesCheck condition here

        let attacked = game.board.at(new_mov.to_pos);
        let new_mov = InCheckingMove {
            attacked: Some(*attacked),
            ..new_mov
        };
        
        match attacked {
            BoardSpace::Blank => (),
            BoardSpace::Some(piece)
                if piece.colour == game.player
                    .expect("There needs to be a player playing for this to work") =>
                        return Err(new_mov.to_invalid(MoveErr::CannotAttackYourOwnPieces)),
            BoardSpace::Some(_) => (),
        }

        // Add StillInCheckAfterMove condition here
        Ok(ValidMove {
            from_pos: new_mov.from_pos,
            mover:    new_mov.mover.unwrap(),
            to_pos:   new_mov.to_pos,
            attacked: new_mov.attacked.unwrap(),
        })
    }
}

#[derive(Debug, Copy, Clone)]
pub struct InvalidMove {
    from_pos: BoardPosition,
    mover: Option<Piece>,
    to_pos: BoardPosition,
    attacked: Option<BoardSpace>,
    move_err: MoveErr,
}

impl InvalidMove {
    pub fn move_err(&self) -> MoveErr {
        self.move_err
    }
}

#[derive(Debug, Copy, Clone)]
pub struct ValidMove {
    pub from_pos: BoardPosition,
    pub mover: Piece,
    pub to_pos: BoardPosition,
    pub attacked: BoardSpace,
}

impl ValidMove {
    pub fn move_vec(&self) -> MoveVector {
        Vec2 {
            x: (self.to_pos.x - self.from_pos.x) as i32,
            y: (self.to_pos.y - self.from_pos.y) as i32,
        }
    }
}
