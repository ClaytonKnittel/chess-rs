use std::fmt::{Debug, Display};

use abstract_game::{Game, GameMoveIterator, GamePlayer, GameResult};

use crate::{
    piece::{ChessPiece, ChessPieces},
    position::Pos,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChessMove {}

#[derive(Clone)]
struct ChessMeta {
    castle: u8,
    turn: u32,
}

impl ChessMeta {
    const NO_WHITE_CASTLE_KINGSIDE: u8 = 0b0000_0001;
    const NO_WHITE_CASTLE_QUEENSIDE: u8 = 0b0000_0010;
    const NO_BLACK_CASTLE_KINGSIDE: u8 = 0b0000_0100;
    const NO_BLACK_CASTLE_QUEENSIDE: u8 = 0b0000_1000;

    fn new() -> Self {
        Self { castle: 0, turn: 0 }
    }

    fn turn(&self) -> u32 {
        self.turn
    }
}

pub struct ChessMoveIter {}

impl GameMoveIterator for ChessMoveIter {
    type Game = Chess;

    fn next(&mut self, _game: &Chess) -> Option<ChessMove> {
        None
    }
}

#[derive(Clone)]
pub struct Chess {
    white_pieces: ChessPieces,
    black_pieces: ChessPieces,
    meta: ChessMeta,
}

impl Chess {
    pub fn new() -> Self {
        Self {
            white_pieces: ChessPieces::white_pieces(),
            black_pieces: ChessPieces::black_pieces(),
            meta: ChessMeta::new(),
        }
    }
}

impl Game for Chess {
    type Move = ChessMove;
    type MoveGenerator = ChessMoveIter;

    fn move_generator(&self) -> Self::MoveGenerator {
        ChessMoveIter {}
    }

    fn make_move(&mut self, m: Self::Move) {
        todo!()
    }

    fn current_player(&self) -> GamePlayer {
        if self.meta.turn() % 2 == 0 {
            GamePlayer::Player1
        } else {
            GamePlayer::Player2
        }
    }

    fn finished(&self) -> GameResult {
        todo!()
    }
}

impl Debug for Chess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut board = [None; Pos::BOARD_SIZE];
        for (piece, pos) in self.white_pieces.each_piece() {
            let index = pos.index();
            debug_assert!(board[index].is_none());
            board[index] = Some((piece, true));
        }
        for (piece, pos) in self.black_pieces.each_piece() {
            let index = pos.index();
            debug_assert!(board[index].is_none());
            board[index] = Some((piece, false));
        }

        let box_drawings = ['│', '─', '┌', '└', '┐', '┘', '├', '┤', '┬', '┴', '┼'];

        writeln!(f, "┌───┬───┬───┬───┬───┬───┬───┬───┐")?;
        for row in (0..Pos::BOARD_WIDTH as u32).rev() {
            write!(f, "│")?;
            for col in 0..Pos::BOARD_WIDTH as u32 {
                let index = Pos { row, col }.index();
                if let Some((piece, white)) = board[index] {
                    write!(f, " {} │", piece.print_char(white))?;
                } else {
                    write!(f, "   │")?;
                }
            }
            writeln!(f)?;
            if row != 0 {
                writeln!(f, "├───┼───┼───┼───┼───┼───┼───┼───┤")?;
            }
        }
        writeln!(f, "└───┴───┴───┴───┴───┴───┴───┴───┘")?;

        Ok(())
    }
}

impl Display for Chess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
