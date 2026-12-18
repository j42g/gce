use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::searching::search::*;
use crate::gce::moves::move_generation::*;

pub fn eval(board: &Position) -> i32 {
    let mut eval: i32 = 0;
    let mut total_piece_count = 0;

    // material + positional value of that material
    for piece in Piece::NOT_ALL_PIECES {
        let count = board.get_piece_count(piece);
        total_piece_count += count;
        eval += (count as i32) * PIECE_EVAL[piece.index()];
        let pieces = board.get_sq_of(piece);
        for sq in pieces {
            eval += POSITIONAL_VALUES[piece.index()][sq.index()];
        }
    }

    eval += ((board.get_piece_count(Piece::WPawn) as i32) - (board.get_piece_count(Piece::BPawn)  as i32)) * 100;

    // castling rights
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

    let endgame_weight = 1f64 - (total_piece_count as f64)/14f64;
    // pawns
    let mut white_pawn_file_counts: [u8; 8] = [0; 8];
    let mut white_pawn_file_least_advanced: [Rank; 8] = [Rank::Rank8; 8]; // [file] -> rank of least advanced pawn 
    let white_pawns = board.get_sq_of(Piece::WPawn);
    for pawn in white_pawns.iter() {
        let sq = pawn.index();
        eval += WHITE_PAWN_POS_VALUES[sq] + ((endgame_weight*WHITE_PAWN_ENDGAME_POS_VALUE[sq])  as i32);
        white_pawn_file_counts[pawn.get_file() as usize] += 1;
        if (pawn.get_rank() as u8) < white_pawn_file_least_advanced[pawn.get_file() as usize] as u8 {
            white_pawn_file_least_advanced[pawn.get_file() as usize] = pawn.get_rank();
        }
    }

    let mut black_pawn_file_counts: [u8; 8] = [0; 8];
    let mut black_pawn_file_least_advanced: [Rank; 8] = [Rank::Rank1; 8]; // [file] -> rank of least advanced pawn 
    let black_pawns = board.get_sq_of(Piece::BPawn);
    for pawn in black_pawns.iter() {
        let sq = pawn.index();
        eval += BLACK_PAWN_POS_VALUES[sq] + ((endgame_weight*BLACK_PAWN_ENDGAME_POS_VALUE[sq])  as i32);
        black_pawn_file_counts[pawn.get_file() as usize] += 1;
        if (pawn.get_rank() as u8) > black_pawn_file_least_advanced[pawn.get_file() as usize] as u8 {
            black_pawn_file_least_advanced[pawn.get_file() as usize] = pawn.get_rank();
        }
    }



    // pawn structure
    for count in white_pawn_file_counts {
        if count == 2 {
            eval -= 40;
        } else if count >= 3 {
            eval -= 80;
        }
    }

    for count in black_pawn_file_counts {
        if count == 2 {
            eval += 40;
        } else if count >= 3 {
            eval += 80;
        }
    }

    // passed pawns
    for pawn in white_pawns.iter() {
        let pawn_rank_u8 = pawn.get_rank() as u8;
        let pawn_file_usize = pawn.get_file() as usize;
        if pawn_rank_u8 < black_pawn_file_least_advanced[pawn_file_usize] as u8 {
            continue;
        }
        if pawn.get_file() != File::AFile {
            if pawn_rank_u8 < black_pawn_file_least_advanced[pawn_file_usize - 1] as u8 {
                continue;
            }
        }
        if pawn.get_file() != File::HFile {
            if pawn_rank_u8 < black_pawn_file_least_advanced[pawn_file_usize + 1] as u8 {
                continue;
            }
        }
        eval += 100;
    }
    for pawn in black_pawns.iter() {
        let pawn_rank_u8 = pawn.get_rank() as u8;
        let pawn_file_usize = pawn.get_file() as usize;
        if pawn_rank_u8 > white_pawn_file_least_advanced[pawn_file_usize] as u8 {
            continue;
        }
        if pawn.get_file() != File::AFile {
            if pawn_rank_u8 > white_pawn_file_least_advanced[pawn_file_usize - 1] as u8 {
                continue;
            }
        }
        if pawn.get_file() != File::HFile {
            if pawn_rank_u8 > white_pawn_file_least_advanced[pawn_file_usize + 1] as u8 {
                continue;
            }
        }
        eval -= 100;
    }

    // king
    let white_king = board.get_sq_of(Piece::WKing)[0];
    eval += WHITE_KING_POS_VALUES[white_king.index()] + ((endgame_weight*WHITE_KING_ENDGAME_POS_VALUE[white_king.index()])  as i32);

    let black_king = board.get_sq_of(Piece::BKing)[0];
    eval += BLACK_KING_POS_VALUES[black_king.index()] + ((endgame_weight*BLACK_KING_ENDGAME_POS_VALUE[black_king.index()])  as i32);

    let mut pawn_count = 0;
    if white_king.get_rank() != Rank::Rank8 {
        if board.at_sq(white_king.add(Direction::North)) == Piece::WPawn {
            pawn_count += 1;
        }
        if white_king.get_file() != File::AFile {
            if board.at_sq(white_king.add(Direction::NorthWest)) == Piece::WPawn {
                pawn_count += 1;
            }
        }
        if white_king.get_file() != File::HFile {
            if board.at_sq(white_king.add(Direction::NorthEast)) == Piece::WPawn {
                pawn_count += 1;
            }
        }
    }
    eval += pawn_count * 40;

    pawn_count = 0;
    if black_king.get_rank() != Rank::Rank1 {
        if board.at_sq(black_king.add(Direction::South)) == Piece::BPawn {
            pawn_count += 1;
        }
        if black_king.get_file() != File::AFile {
            if board.at_sq(black_king.add(Direction::SouthWest)) == Piece::BPawn {
                pawn_count += 1;
            }
        }
        if black_king.get_file() != File::HFile {
            if board.at_sq(black_king.add(Direction::SouthEast)) == Piece::BPawn {
                pawn_count += 1;
            }
        }
    }
    eval -= pawn_count * 40;

    if board.get_piece_count(Piece::WBishop) >= 2 {
        eval += 50
    }
    if board.get_piece_count(Piece::BBishop) >= 2 {
        eval -= 50
    }

    eval
}

pub const BISHOP_PAIR_BONUS: i32 = 50;
pub const ROOK_ON_OPEN_FILE_BONUS: i32 = 40;
pub const ISOLATED_PAWN_PENALITY: i32 = -30;
pub const DOUBLE_PAWN_PENALITY: i32 = -40;
pub const TRIPLED_PAWN_PENALITY: i32 = -80;
pub const PASSED_PAWN_BONUS: i32 = 100;
pub const PAWN_INFRONT_OF_KING: i32 = 20;

pub const PIECE_EVAL: [i32; 16] = [0, 100, 325, 325, 500, 975, 2000, 0, 0, -100, -325, -325, -500, -975, -2000, 0];
pub const PIECE_EVAL_UNBAISED: [i32; 16] = [0, 100, 325, 325, 500, 975, 2000, 0, 0, 100, 325, 325, 500, 975, 2000, 0];  // king is 2k on purpose
pub const POSITIONAL_VALUES: [[i32; 64]; 16] = [[0; 64], [0; 64], WHITE_KNIGHT_POS_VALUES, WHITE_BISHOP_POS_VALUES, WHITE_ROOK_POS_VALUES, WHITE_QUEEN_POS_VALUES, [0; 64], [0; 64],
                                                [0; 64], [0; 64], BLACK_KNIGHT_POS_VALUES, BLACK_BISHOP_POS_VALUES, BLACK_ROOK_POS_VALUES, BLACK_QUEEN_POS_VALUES, [0; 64], [0; 64]];



pub const WHITE_PAWN_POS_VALUES: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    20, 20, 10, -10, -10, 10, 20, 20,
    -20, -20, 11, 15, 15, 11, -20, -20,
    -20, -20, 12, 30, 30, 12, -20, -20,
    15, 15, 15, 30, 30, 15, 15, 15,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

pub const WHITE_KNIGHT_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0,
    2, 10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 25, 25, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 30, 30, 30, 30, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0, 
];

pub const WHITE_BISHOP_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0,
    2, 10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0,
];

pub const WHITE_ROOK_POS_VALUES: [i32; 64] = [
    0,  5, 20, 20, 20, 20,  5, 0,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    20, 40, 40, 40, 40, 40, 40, 20,
    0, 5, 5, 5, 5, 5, 5, 0,
];

pub const WHITE_QUEEN_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0, 2,
    10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0,
];

pub const WHITE_KING_POS_VALUES: [i32; 64] = [
    25, 40, 20, 0, 0, 20, 40, 25,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0
];

pub const WHITE_PAWN_ENDGAME_POS_VALUE: [f64; 64] = [ 0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64, 
10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 
20f64, 20f64, 20f64, 20f64, 20f64, 20f64, 20f64, 20f64, 
40f64, 40f64, 40f64, 40f64, 40f64, 40f64, 40f64, 40f64, 
50f64, 50f64, 50f64, 50f64, 50f64, 50f64, 50f64, 50f64, 
70f64, 70f64, 70f64, 70f64, 70f64, 70f64, 70f64, 70f64, 
100f64, 100f64, 100f64, 100f64, 100f64, 100f64, 100f64, 100f64, 
 0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64];

pub const WHITE_KING_ENDGAME_POS_VALUE: [f64; 64] = [
-15f64, -10f64, -10f64,-10f64, -10f64, -10f64, -10f64,-15f64, 
-10f64,  -7f64, -3f64,  -3f64,  -3f64, -3f64,  -7f64, -10f64, 
-10f64,  -3f64,  0f64,   2f64,   2f64,  0f64,  -3f64, -10f64, 
-10f64,  -3f64,  2f64,   6f64,   6f64,  2f64,  -3f64, -10f64, 
-10f64,  -3f64,  2f64,   6f64,   6f64,  2f64,  -3f64, -10f64, 
-10f64,  -3f64,  0f64,   2f64,   2f64,  0f64,  -3f64, -10f64, 
-10f64,  -7f64, -3f64,  -3f64,  -3f64, -3f64,  -7f64, -10f64,
-15f64, -10f64,-10f64,- 10f64, -10f64, -10f64, -10f64,-15f64];

pub const BLACK_PAWN_POS_VALUES: [i32; 64] = [ 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
-15, -15, -15, -30, -30, -15, -15, -15, 
20, 20, -12, -30, -30, -12, 20, 20, 
20, 20, -11, -15, -15, -11, 20, 20, 
-20, -20, -10, 10, 10, -10, -20, -20, 
 0,  0,  0,  0,  0,  0,  0,  0];

pub const BLACK_KNIGHT_POS_VALUES: [i32; 64] = [ 0, -2, -8, -8, -8, -8, -2,  0, 
-2, -10, -12, -14, -14, -12, -10, -2, 
-8, -12, -30, -30, -30, -30, -12, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -14, -20, -25, -25, -20, -14, -8, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-2, -10, -12, -14, -14, -12, -10, -2, 
 0, -2, -8, -8, -8, -8, -2,  0];

pub const BLACK_BISHOP_POS_VALUES: [i32; 64] = [ 0, -2, -8, -8, -8, -8, -2,  0, 
-2, -10, -12, -14, -14, -12, -10, -2, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-2, -10, -12, -14, -14, -12, -10, -2, 
 0, -2, -8, -8, -8, -8, -2,  0];

pub const BLACK_ROOK_POS_VALUES: [i32; 64] = [ 0, -5, -5, -5, -5, -5, -5,  0, 
-20, -40, -40, -40, -40, -40, -40, -20, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
 0, -5, -20, -20, -20, -20, -5,  0];

pub const BLACK_QUEEN_POS_VALUES: [i32; 64] = [ 0, -2, -8, -8, -8, -8, -2,  0, 
-2, -10, -12, -14, -14, -12, -10, -2, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-2, -10, -12, -14, -14, -12, -10, -2, 
 0, -2, -8, -8, -8, -8, -2,  0];

pub const BLACK_KING_POS_VALUES: [i32; 64] = [ 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
-25, -40, -20,  0,  0, -20, -40, -25];

pub const BLACK_PAWN_ENDGAME_POS_VALUE: [f64; 64] = [-0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64, 
-100f64, -100f64, -100f64, -100f64, -100f64, -100f64, -100f64, -100f64, 
-70f64, -70f64, -70f64, -70f64, -70f64, -70f64, -70f64, -70f64, 
-50f64, -50f64, -50f64, -50f64, -50f64, -50f64, -50f64, -50f64, 
-40f64, -40f64, -40f64, -40f64, -40f64, -40f64, -40f64, -40f64, 
-20f64, -20f64, -20f64, -20f64, -20f64, -20f64, -20f64, -20f64, 
-10f64, -10f64, -10f64, -10f64, -10f64, -10f64, -10f64, -10f64, 
-0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64];

pub const BLACK_KING_ENDGAME_POS_VALUE: [f64; 64] = [15f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 15f64, 
10f64,  7f64,  3f64,  3f64,  3f64,  3f64,  7f64, 10f64, 
10f64,  3f64, -0f64, -2f64, -2f64, -0f64,  3f64, 10f64, 
10f64,  3f64, -2f64, -6f64, -6f64, -2f64,  3f64, 10f64, 
10f64,  3f64, -2f64, -6f64, -6f64, -2f64,  3f64, 10f64, 
10f64,  3f64, -0f64, -2f64, -2f64, -0f64,  3f64, 10f64, 
10f64,  7f64,  3f64,  3f64,  3f64,  3f64,  7f64, 10f64, 
15f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 15f64];


#[test]
pub fn flip() {
    print!("pub const BLACK_PAWN_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_PAWN_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_PAWN_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KNIGHT_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_KNIGHT_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_KNIGHT_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_BISHOP_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_BISHOP_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_BISHOP_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_ROOK_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_ROOK_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_ROOK_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_QUEEN_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_QUEEN_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_QUEEN_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KING_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_KING_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_KING_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_PAWN_ENDGAME_POS_VALUE: [f64; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}f64, ", -WHITE_PAWN_ENDGAME_POS_VALUE[i ^ 56]);
        } else {
            print!("{:2}f64];", -WHITE_PAWN_ENDGAME_POS_VALUE[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KING_ENDGAME_POS_VALUE: [f64; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}f64, ", -WHITE_KING_ENDGAME_POS_VALUE[i ^ 56]);
        } else {
            print!("{:2}f64];", -WHITE_KING_ENDGAME_POS_VALUE[i ^ 56]);
        }
    }
    println!("\n");

    
}

#[test]
pub fn test_eval() {
    let mut board = Position::from_fen("r1b1kb1r/ppp1pppp/2nq1n2/8/2BP4/2N2N2/PPP2PPP/R1BQK2R b KQkq - 5 6");
    let mut index = 0;
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    let stop = Arc::new(AtomicBool::new(false));
    // negamax_search_iterative_deepening(&mut board, &mut move_list, &mut index, 0, 10, 10000000, stop);
}

#[test]
pub fn test_eval_2() {
    let mut board = Position::from_fen("k7/8/8/4P3/8/8/8/K7 w - - 0 1");
    let mut index = 0;
    println!("{}", eval(&board));
}

