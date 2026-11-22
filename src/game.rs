use crate::piece::{PieceColour, PieceType};
use crate::board::Board;
use crate::moverules::{InvalidMove, MoveErr, PartUncheckedMove, UncheckedMove, ValidMove};

#[derive(Debug, Clone)]
pub struct Game {
    board: Board,
    player: Option<PieceColour>,
    moves: Vec<ValidMove>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            board: Board::new(),
            player: None,
            moves: Vec::new(),
        }
    }

    pub fn start_pos() -> Self {
        Self {
            board: Board::start_pos(),
            player: Some(PieceColour::White),
            moves: Vec::new(),
        }
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn player(&self) -> Option<PieceColour> {
        self.player
    }

    pub fn is_in_check(&self) -> bool {
        let king_pos = self.board().king_pos(self.player
            .expect("There needs to be a player playing for this to work"));
        PieceType::any(|p|
            p.any_moves(|m| {
                let poss_move =
                    game.try_to_valid(
                        UncheckedMove {
                            from_pos: king_pos + m,
                            to_pos: king_pos,
                        }
                    );
                if poss_move.is_ok() { return true; }
                false
            })
        )
    }

    pub fn try_unchecked_to_part(&self, mov: &UncheckedMove) -> Result<PartUncheckedMove, MoveErr> {
        if !mov.from_pos().is_in_board_bounds() {
            return Err(MoveErr::FromPositionIsNotInBounds);
        }

        let mover_space = mov.game().board().at(mov.from_pos());
        if mover_space.is_blank() {
            return Err(MoveErr::MoverPieceIsBlankSpace);
        }

        if !mov.to_pos().is_in_board_bounds() {
            return Err(MoveErr::ToPositionIsNotInBounds);
        }

        let mover = mover_space.as_piece();
        if self.player() != Some(mover.colour) {
            return Err(MoveErr::OppositeMovingPieceColour);
        }

        let move_vec = mov.to_pos() - mov.from_pos();
        if mover.piece_type.has_move(move_vec) {
            return Err(MoveErr::PieceDoesNotHaveMove);
        }

        Ok(PartUncheckedMove {
            from_pos: mov.from_pos(),
            mover:    mov.game().board().at(mov.from_pos()).as_piece(),
            to_pos:   mov.to_pos(),
            attacked: *mov.game().board().at(mov.to_pos()),
        })
    }

    pub fn try_part_to_valid(&self, mov: &PartUncheckedMove) -> Result<PartUncheckedMove, MoveErr> {
        if mov.mover().piece_type.move_cond()(self, &mov).is_err() {
            return Err(
                MoveErr::PieceSpecificErr(
                    mov.mover().piece_type.move_cond()(self, &mov).err().unwrap()
                )
            );
        };

        // Add MoveCausesCheck condition here

        match mov.attacked() {
            BoardSpace::Blank => (),
            BoardSpace::Some(piece)
                if piece.colour == mov.game().player()
                    .expect("There needs to be a player playing for this to work") =>
                    return Err(MoveErr::CannotAttackYourOwnPieces),
            BoardSpace::Some(_) => (),
        }

        // Add StillInCheckAfterMove condition here

        Ok(ValidMove {
            from_pos: mov.from_pos(),
            mover:    mov.mover(),
            to_pos:   mov.to_pos(),
            attacked: mov.attacked(),
        })
    }

    pub fn try_get_valid(unc_mov: Self) -> Result<ValidMove, MoveErr> {
        let part_mov: PartUncheckedMove = unc_mov.try_into()?;

        let valid_mov: ValidMove = part_mov.try_into()?;

        Ok(ValidMove {
            from_pos: unc_mov.to_pos(),
            mover: unc_mov.game.board().at(unc_mov.from_pos()).as_piece(),
            to_pos: unc_mov.to_pos(),
            attacked: *unc_mov.game.board().at(unc_mov.to_pos()),
        })
    }
}
