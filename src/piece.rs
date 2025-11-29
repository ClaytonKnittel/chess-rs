use crate::position::Pos;

#[derive(Debug, Clone, Copy)]
pub enum ChessPiece {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}

impl ChessPiece {
    pub fn print_char(&self, white: bool) -> char {
        let letter = match self {
            Self::Pawn => 'P',
            Self::Rook => 'R',
            Self::Knight => 'K',
            Self::Bishop => 'B',
            Self::Queen => 'Q',
            Self::King => 'K',
        };

        if white {
            letter
        } else {
            letter.to_ascii_lowercase()
        }
    }
}

#[derive(Clone)]
struct ChessPieceData {
    data: u8,
}

impl ChessPieceData {
    const PAWN_POSITION_MASK: u8 = 0b0011_1111;
    const PAWN_PROMOTION_QUEEN: u8 = 0b0100_0000;
    const PAWN_PROMOTION_KNIGHT: u8 = 0b1000_0000;

    const ROW_SHIFT: u32 = 3;
    const ROW_MASK: u8 = 0b0011_1000;
    const COL_SHIFT: u32 = 0;
    const COL_MASK: u8 = 0b0000_0111;

    pub const fn new(pos: u8) -> Self {
        Self { data: pos }
    }

    pub const fn row(&self) -> u32 {
        (self.data & Self::ROW_MASK) as u32 >> Self::ROW_SHIFT
    }

    pub const fn col(&self) -> u32 {
        (self.data & Self::COL_MASK) as u32 >> Self::COL_SHIFT
    }

    pub const fn inverted_starting_pos(&self) -> Self {
        debug_assert!((self.data & !Self::PAWN_POSITION_MASK) == 0);
        let inverted = Self {
            data: self.data ^ Self::ROW_MASK,
        };
        debug_assert!(inverted.col() == self.col());
        debug_assert!(inverted.row() == Pos::BOARD_WIDTH as u32 - self.row() - 1);

        inverted
    }

    pub const fn pos(&self) -> Pos {
        Pos {
            row: self.row(),
            col: self.col(),
        }
    }
}

#[derive(Clone)]
#[repr(align(8))]
pub struct ChessPieces {
    /// Layout:
    /// [pawn x 8, rook x 2, knight x 2, bishop x 2, queen, king]
    pieces: [ChessPieceData; Self::PIECES_PER_PLAYER],
}

impl ChessPieces {
    const PIECES_PER_PLAYER: usize = 16;
    const PIECES_LAYOUT: [ChessPiece; Self::PIECES_PER_PLAYER] = [
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Pawn,
        ChessPiece::Rook,
        ChessPiece::Rook,
        ChessPiece::Knight,
        ChessPiece::Knight,
        ChessPiece::Bishop,
        ChessPiece::Bishop,
        ChessPiece::Queen,
        ChessPiece::King,
    ];

    const WHITE_PIECES: [ChessPieceData; Self::PIECES_PER_PLAYER] = [
        // Pawn x 8
        ChessPieceData::new(8),
        ChessPieceData::new(9),
        ChessPieceData::new(10),
        ChessPieceData::new(11),
        ChessPieceData::new(12),
        ChessPieceData::new(13),
        ChessPieceData::new(14),
        ChessPieceData::new(15),
        // Rook x 2
        ChessPieceData::new(0),
        ChessPieceData::new(7),
        // Knight x 2
        ChessPieceData::new(1),
        ChessPieceData::new(6),
        // Bishop x 2
        ChessPieceData::new(2),
        ChessPieceData::new(5),
        // Queen
        ChessPieceData::new(3),
        // King
        ChessPieceData::new(4),
    ];
    const BLACK_PIECES: [ChessPieceData; Self::PIECES_PER_PLAYER] =
        Self::inverted_starting_pieces(Self::WHITE_PIECES);

    const fn inverted_starting_pieces(
        mut pieces: [ChessPieceData; Self::PIECES_PER_PLAYER],
    ) -> [ChessPieceData; Self::PIECES_PER_PLAYER] {
        let mut i = 0;
        while i < pieces.len() {
            pieces[i] = pieces[i].inverted_starting_pos();
            i += 1;
        }
        pieces
    }

    pub const fn white_pieces() -> Self {
        Self {
            pieces: Self::WHITE_PIECES,
        }
    }

    pub const fn black_pieces() -> Self {
        Self {
            pieces: Self::BLACK_PIECES,
        }
    }

    pub fn each_piece(&self) -> impl Iterator<Item = (ChessPiece, Pos)> {
        Self::PIECES_LAYOUT
            .iter()
            .cloned()
            .zip(self.pieces.iter().map(ChessPieceData::pos))
    }
}
