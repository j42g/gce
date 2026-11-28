use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;

pub fn eval(board: &NormalBoard) -> i32 {
    let mut eval: i32 = 0;
    let mut curr_piece;
    for sq_u8 in 0..64 { 
        curr_piece = board.at_sq(Square::from_u8(sq_u8));
        eval += match curr_piece { // material
            Piece::BPawn    => -WHITE_PAWN_POS_VALUES[(64 - sq_u8) as usize],
            Piece::WPawn    => WHITE_PAWN_POS_VALUES[sq_u8 as usize],
            Piece::BKnight  => -300,
            Piece::WKnight  => 100,
            Piece::BBishop  => -330,
            Piece::WBishop  => 330,
            Piece::BRook    => -500,
            Piece::WRook    => 500,
            Piece::BQueen   => -900,
            Piece::WQueen   => 900,
            Piece::BKing    => -20000,
            Piece::WKing    => 20000,
            Piece::NoPiece  => 0
        }

    }
    eval
}


const WHITE_PAWN_POS_VALUES: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    100, 100, 100, 100, 100, 100, 100, 100,
    110, 110, 110, 110, 110, 110, 110, 110,
    120, 120, 125, 130, 130, 125, 120, 120,
    150, 150, 155, 160, 160, 155, 150, 150,
    300, 300, 300, 300, 300, 300, 300, 300,
    700, 700, 700, 700, 700, 700, 700, 700,
    0, 0, 0, 0, 0, 0, 0, 0,
];