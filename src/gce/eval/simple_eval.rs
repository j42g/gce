use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::searching::search::*;

pub fn eval(board: &NormalBoard) -> i32 {
    let mut eval: i32 = 0;
    let mut curr_piece;
    for sq_u8 in 0..64 { 
        curr_piece = board.at_sq(Square::from_u8(sq_u8));
        eval += match curr_piece { // material
            Piece::BPawn    => -100 - PAWN_POS_VALUES[(56 ^ sq_u8) as usize],
            Piece::WPawn    => 100 + PAWN_POS_VALUES[sq_u8 as usize],
            Piece::BKnight  => -300 - KNIGHT_POS_VALUES[(56 ^ sq_u8) as usize],
            Piece::WKnight  => 300 + KNIGHT_POS_VALUES[sq_u8 as usize],
            Piece::BBishop  => -330 - BISHOP_POS_VALUES[(56 ^ sq_u8) as usize],
            Piece::WBishop  => 330 + BISHOP_POS_VALUES[sq_u8 as usize],
            Piece::BRook    => -510 - ROOK_POS_VALUES[(56 ^ sq_u8) as usize],
            Piece::WRook    => 510 + ROOK_POS_VALUES[sq_u8 as usize],
            Piece::BQueen   => -900 - QUEEN_POS_VALUES[(56 ^ sq_u8) as usize],
            Piece::WQueen   => 900 + QUEEN_POS_VALUES[sq_u8 as usize],
            Piece::BKing    => -20000 - KING_POS_VALUES[(56 ^ sq_u8) as usize],
            Piece::WKing    => 20000 + KING_POS_VALUES[sq_u8 as usize],
            Piece::NoPiece  => 0
        }

    }
    if board.get_castling_rights().can_white_kingside_castle() {
        eval += 10;
    }
    if board.get_castling_rights().can_white_queenside_castle() {
        eval += 10;
    }
    if board.get_castling_rights().can_black_kingside_castle() {
        eval -= 10;
    }
    if board.get_castling_rights().can_black_queenside_castle() {
        eval -= 10;
    }
    eval
}

pub const PIECE_EVAL: [i32; 16] = [0, 100, 300, 330, 500, 900, 2000, 0, 0, -100, -300, -330, -500, -900, -2000, 0];
pub const PIECE_EVAL_UNBAISED: [i32; 16] = [0, 100, 300, 330, 500, 900, 2000, 0, 0, 100, 300, 330, 500, 900, 2000, 0];  // king is 2k on purpose


pub const PAWN_POS_VALUES: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    10, 10, 10, 10, 10, 10, 10, 10,
    11, 11, 11, 5, 5, 11, 11, 11,
    12, 12, 12, 20, 20, 12, 12, 12,
    15, 15, 15, 10, 10, 15, 15, 15,
    20, 20, 20, 20, 20, 20, 20, 20,
    70, 70, 70, 70, 70, 70, 70, 70,
    0, 0, 0, 0, 0, 0, 0, 0,
];

pub const KNIGHT_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0,
    2, 10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0, 
];

pub const BISHOP_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0,
    2, 10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0,
];

pub const ROOK_POS_VALUES: [i32; 64] = [
    0, 0, 20, 20, 20, 20, 0, 0,
    0, 10, 10, 10, 10, 10, 10, 0,
    0, 10, 10, 10, 10, 10, 10, 0,
    0, 10, 10, 10, 10, 10, 10, 0,
    0, 10, 10, 10, 10, 10, 10, 0,
    0, 10, 10, 10, 10, 10, 10, 0,
    20, 40, 40, 40, 40, 40, 40, 20,
    0, 0, 0, 0, 0, 0, 0, 0,
];

pub const QUEEN_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0, 2,
    10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0,
];

pub const KING_POS_VALUES: [i32; 64] = [
    25, 40, 20, 0, 0, 20, 40, 25,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0
];