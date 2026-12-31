use strum::IntoEnumIterator;

use crate::piece::{PieceColour, PieceType};
use crate::board::{Board, BoardSpace};
use crate::moverules::{InputtedMove, ValidMove};

#[derive(Debug, Clone)]
pub struct Game {
    pub board: Board,
    pub player: Option<PieceColour>,
    pub moves: Vec<ValidMove>,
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

    pub fn move_piece(&mut self, mov: &ValidMove) {
        *self.board.at_mut(mov.to_pos) = BoardSpace::Some(mov.mover);
        *self.board.at_mut(mov.from_pos) = BoardSpace::Blank;
    }

    pub fn is_in_check(&self) -> bool {
        let king_pos = self.board.king_pos(self.player
            .expect("There needs to be a player playing for this to work"));
        PieceType::iter().any(|p|
            p.any_moves(|m| {
                let poss_move =
                    InputtedMove {
                        from_pos: king_pos + m,
                        to_pos: king_pos,
                    }.try_to_valid(self);
                if poss_move.is_ok() { return true; }
                false
            })
        )
    }
}
