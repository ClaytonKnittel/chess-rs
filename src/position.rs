pub struct Pos {
    pub row: u32,
    pub col: u32,
}

impl Pos {
    pub const BOARD_WIDTH: usize = 8;
    pub const BOARD_SIZE: usize = Self::BOARD_WIDTH.pow(2);

    pub const fn index(&self) -> usize {
        self.row as usize * Self::BOARD_WIDTH + self.col as usize
    }
}
