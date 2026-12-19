use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;


pub const MOVE_ARRAY_SIZE: usize = 4096;
pub const KING_MOVES: [&[Square]; 64] = [&[Sq::A2, Sq::B1, Sq::B2], &[Sq::A1, Sq::A2, Sq::B2, Sq::C1, Sq::C2], &[Sq::B1, Sq::B2, Sq::C2, Sq::D1, Sq::D2], &[Sq::C1, Sq::C2, Sq::D2, Sq::E1, Sq::E2], &[Sq::D1, Sq::D2, Sq::E2, Sq::F1, Sq::F2], &[Sq::E1, Sq::E2, Sq::F2, Sq::G1, Sq::G2], &[Sq::F1, Sq::F2, Sq::G2, Sq::H1, Sq::H2], &[Sq::G1, Sq::G2, Sq::H2], &[Sq::A1, Sq::A3, Sq::B1, Sq::B2, Sq::B3], &[Sq::A1, Sq::A2, Sq::A3, Sq::B1, Sq::B3, Sq::C1, Sq::C2, Sq::C3], &[Sq::B1, Sq::B2, Sq::B3, Sq::C1, Sq::C3, Sq::D1, Sq::D2, Sq::D3], &[Sq::C1, Sq::C2, Sq::C3, Sq::D1, Sq::D3, Sq::E1, Sq::E2, Sq::E3], &[Sq::D1, Sq::D2, Sq::D3, Sq::E1, Sq::E3, Sq::F1, Sq::F2, Sq::F3], &[Sq::E1, Sq::E2, Sq::E3, Sq::F1, Sq::F3, Sq::G1, Sq::G2, Sq::G3], &[Sq::F1, Sq::F2, Sq::F3, Sq::G1, Sq::G3, Sq::H1, Sq::H2, Sq::H3], &[Sq::G1, Sq::G2, Sq::G3, Sq::H1, Sq::H3], &[Sq::A2, Sq::A4, Sq::B2, Sq::B3, Sq::B4], &[Sq::A2, Sq::A3, Sq::A4, Sq::B2, Sq::B4, Sq::C2, Sq::C3, Sq::C4], &[Sq::B2, Sq::B3, Sq::B4, Sq::C2, Sq::C4, Sq::D2, Sq::D3, Sq::D4], &[Sq::C2, Sq::C3, Sq::C4, Sq::D2, Sq::D4, Sq::E2, Sq::E3, Sq::E4], &[Sq::D2, Sq::D3, Sq::D4, Sq::E2, Sq::E4, Sq::F2, Sq::F3, Sq::F4], &[Sq::E2, Sq::E3, Sq::E4, Sq::F2, Sq::F4, Sq::G2, Sq::G3, Sq::G4], &[Sq::F2, Sq::F3, Sq::F4, Sq::G2, Sq::G4, Sq::H2, Sq::H3, Sq::H4], &[Sq::G2, Sq::G3, Sq::G4, Sq::H2, Sq::H4], &[Sq::A3, Sq::A5, Sq::B3, Sq::B4, Sq::B5], &[Sq::A3, Sq::A4, Sq::A5, Sq::B3, Sq::B5, Sq::C3, Sq::C4, Sq::C5], &[Sq::B3, Sq::B4, Sq::B5, Sq::C3, Sq::C5, Sq::D3, Sq::D4, Sq::D5], &[Sq::C3, Sq::C4, Sq::C5, Sq::D3, Sq::D5, Sq::E3, Sq::E4, Sq::E5], &[Sq::D3, Sq::D4, Sq::D5, Sq::E3, Sq::E5, Sq::F3, Sq::F4, Sq::F5], &[Sq::E3, Sq::E4, Sq::E5, Sq::F3, Sq::F5, Sq::G3, Sq::G4, Sq::G5], &[Sq::F3, Sq::F4, Sq::F5, Sq::G3, Sq::G5, Sq::H3, Sq::H4, Sq::H5], &[Sq::G3, Sq::G4, Sq::G5, Sq::H3, Sq::H5], &[Sq::A4, Sq::A6, Sq::B4, Sq::B5, Sq::B6], &[Sq::A4, Sq::A5, Sq::A6, Sq::B4, Sq::B6, Sq::C4, Sq::C5, Sq::C6], &[Sq::B4, Sq::B5, Sq::B6, Sq::C4, Sq::C6, Sq::D4, Sq::D5, Sq::D6], &[Sq::C4, Sq::C5, Sq::C6, Sq::D4, Sq::D6, Sq::E4, Sq::E5, Sq::E6], &[Sq::D4, Sq::D5, Sq::D6, Sq::E4, Sq::E6, Sq::F4, Sq::F5, Sq::F6], &[Sq::E4, Sq::E5, Sq::E6, Sq::F4, Sq::F6, Sq::G4, Sq::G5, Sq::G6], &[Sq::F4, Sq::F5, Sq::F6, Sq::G4, Sq::G6, Sq::H4, Sq::H5, Sq::H6], &[Sq::G4, Sq::G5, Sq::G6, Sq::H4, Sq::H6], &[Sq::A5, Sq::A7, Sq::B5, Sq::B6, Sq::B7], &[Sq::A5, Sq::A6, Sq::A7, Sq::B5, Sq::B7, Sq::C5, Sq::C6, Sq::C7], &[Sq::B5, Sq::B6, Sq::B7, Sq::C5, Sq::C7, Sq::D5, Sq::D6, Sq::D7], &[Sq::C5, Sq::C6, Sq::C7, Sq::D5, Sq::D7, Sq::E5, Sq::E6, Sq::E7], &[Sq::D5, Sq::D6, Sq::D7, Sq::E5, Sq::E7, Sq::F5, Sq::F6, Sq::F7], &[Sq::E5, Sq::E6, Sq::E7, Sq::F5, Sq::F7, Sq::G5, Sq::G6, Sq::G7], &[Sq::F5, Sq::F6, Sq::F7, Sq::G5, Sq::G7, Sq::H5, Sq::H6, Sq::H7], &[Sq::G5, Sq::G6, Sq::G7, Sq::H5, Sq::H7], &[Sq::A6, Sq::A8, Sq::B6, Sq::B7, Sq::B8], &[Sq::A6, Sq::A7, Sq::A8, Sq::B6, Sq::B8, Sq::C6, Sq::C7, Sq::C8], &[Sq::B6, Sq::B7, Sq::B8, Sq::C6, Sq::C8, Sq::D6, Sq::D7, Sq::D8], &[Sq::C6, Sq::C7, Sq::C8, Sq::D6, Sq::D8, Sq::E6, Sq::E7, Sq::E8], &[Sq::D6, Sq::D7, Sq::D8, Sq::E6, Sq::E8, Sq::F6, Sq::F7, Sq::F8], &[Sq::E6, Sq::E7, Sq::E8, Sq::F6, Sq::F8, Sq::G6, Sq::G7, Sq::G8], &[Sq::F6, Sq::F7, Sq::F8, Sq::G6, Sq::G8, Sq::H6, Sq::H7, Sq::H8], &[Sq::G6, Sq::G7, Sq::G8, Sq::H6, Sq::H8], &[Sq::A7, Sq::B7, Sq::B8], &[Sq::A7, Sq::A8, Sq::B7, Sq::C7, Sq::C8], &[Sq::B7, Sq::B8, Sq::C7, Sq::D7, Sq::D8], &[Sq::C7, Sq::C8, Sq::D7, Sq::E7, Sq::E8], &[Sq::D7, Sq::D8, Sq::E7, Sq::F7, Sq::F8], &[Sq::E7, Sq::E8, Sq::F7, Sq::G7, Sq::G8], &[Sq::F7, Sq::F8, Sq::G7, Sq::H7, Sq::H8], &[Sq::G7, Sq::G8, Sq::H7]];
pub const KNIGHT_MOVES: [&[Square]; 64] = [&[Sq::C2, Sq::B3], &[Sq::D2, Sq::C3, Sq::A3], &[Sq::E2, Sq::A2, Sq::D3, Sq::B3], &[Sq::F2, Sq::B2, Sq::E3, Sq::C3], &[Sq::G2, Sq::C2, Sq::F3, Sq::D3], &[Sq::H2, Sq::D2, Sq::G3, Sq::E3], &[Sq::E2, Sq::H3, Sq::F3], &[Sq::F2, Sq::G3], &[Sq::C3, Sq::C1, Sq::B4], &[Sq::D3, Sq::D1, Sq::C4, Sq::A4], &[Sq::E3, Sq::E1, Sq::A3, Sq::A1, Sq::D4, Sq::B4], &[Sq::F3, Sq::F1, Sq::B3, Sq::B1, Sq::E4, Sq::C4], &[Sq::G3, Sq::G1, Sq::C3, Sq::C1, Sq::F4, Sq::D4], &[Sq::H3, Sq::H1, Sq::D3, Sq::D1, Sq::G4, Sq::E4], &[Sq::E3, Sq::E1, Sq::H4, Sq::F4], &[Sq::F3, Sq::F1, Sq::G4], &[Sq::C4, Sq::C2, Sq::B5, Sq::B1], &[Sq::D4, Sq::D2, Sq::C5, Sq::A5, Sq::C1, Sq::A1], &[Sq::E4, Sq::E2, Sq::A4, Sq::A2, Sq::D5, Sq::B5, Sq::D1, Sq::B1], &[Sq::F4, Sq::F2, Sq::B4, Sq::B2, Sq::E5, Sq::C5, Sq::E1, Sq::C1], &[Sq::G4, Sq::G2, Sq::C4, Sq::C2, Sq::F5, Sq::D5, Sq::F1, Sq::D1], &[Sq::H4, Sq::H2, Sq::D4, Sq::D2, Sq::G5, Sq::E5, Sq::G1, Sq::E1], &[Sq::E4, Sq::E2, Sq::H5, Sq::F5, Sq::H1, Sq::F1], &[Sq::F4, Sq::F2, Sq::G5, Sq::G1], &[Sq::C5, Sq::C3, Sq::B6, Sq::B2], &[Sq::D5, Sq::D3, Sq::C6, Sq::A6, Sq::C2, Sq::A2], &[Sq::E5, Sq::E3, Sq::A5, Sq::A3, Sq::D6, Sq::B6, Sq::D2, Sq::B2], &[Sq::F5, Sq::F3, Sq::B5, Sq::B3, Sq::E6, Sq::C6, Sq::E2, Sq::C2], &[Sq::G5, Sq::G3, Sq::C5, Sq::C3, Sq::F6, Sq::D6, Sq::F2, Sq::D2], &[Sq::H5, Sq::H3, Sq::D5, Sq::D3, Sq::G6, Sq::E6, Sq::G2, Sq::E2], &[Sq::E5, Sq::E3, Sq::H6, Sq::F6, Sq::H2, Sq::F2], &[Sq::F5, Sq::F3, Sq::G6, Sq::G2], &[Sq::C6, Sq::C4, Sq::B7, Sq::B3], &[Sq::D6, Sq::D4, Sq::C7, Sq::A7, Sq::C3, Sq::A3], &[Sq::E6, Sq::E4, Sq::A6, Sq::A4, Sq::D7, Sq::B7, Sq::D3, Sq::B3], &[Sq::F6, Sq::F4, Sq::B6, Sq::B4, Sq::E7, Sq::C7, Sq::E3, Sq::C3], &[Sq::G6, Sq::G4, Sq::C6, Sq::C4, Sq::F7, Sq::D7, Sq::F3, Sq::D3], &[Sq::H6, Sq::H4, Sq::D6, Sq::D4, Sq::G7, Sq::E7, Sq::G3, Sq::E3], &[Sq::E6, Sq::E4, Sq::H7, Sq::F7, Sq::H3, Sq::F3], &[Sq::F6, Sq::F4, Sq::G7, Sq::G3], &[Sq::C7, Sq::C5, Sq::B8, Sq::B4], &[Sq::D7, Sq::D5, Sq::C8, Sq::A8, Sq::C4, Sq::A4], &[Sq::E7, Sq::E5, Sq::A7, Sq::A5, Sq::D8, Sq::B8, Sq::D4, Sq::B4], &[Sq::F7, Sq::F5, Sq::B7, Sq::B5, Sq::E8, Sq::C8, Sq::E4, Sq::C4], &[Sq::G7, Sq::G5, Sq::C7, Sq::C5, Sq::F8, Sq::D8, Sq::F4, Sq::D4], &[Sq::H7, Sq::H5, Sq::D7, Sq::D5, Sq::G8, Sq::E8, Sq::G4, Sq::E4], &[Sq::E7, Sq::E5, Sq::H8, Sq::F8, Sq::H4, Sq::F4], &[Sq::F7, Sq::F5, Sq::G8, Sq::G4], &[Sq::C8, Sq::C6, Sq::B5], &[Sq::D8, Sq::D6, Sq::C5, Sq::A5], &[Sq::E8, Sq::E6, Sq::A8, Sq::A6, Sq::D5, Sq::B5], &[Sq::F8, Sq::F6, Sq::B8, Sq::B6, Sq::E5, Sq::C5], &[Sq::G8, Sq::G6, Sq::C8, Sq::C6, Sq::F5, Sq::D5], &[Sq::H8, Sq::H6, Sq::D8, Sq::D6, Sq::G5, Sq::E5], &[Sq::E8, Sq::E6, Sq::H5, Sq::F5], &[Sq::F8, Sq::F6, Sq::G5], &[Sq::C7, Sq::B6], &[Sq::D7, Sq::C6, Sq::A6], &[Sq::E7, Sq::A7, Sq::D6, Sq::B6], &[Sq::F7, Sq::B7, Sq::E6, Sq::C6], &[Sq::G7, Sq::C7, Sq::F6, Sq::D6], &[Sq::H7, Sq::D7, Sq::G6, Sq::E6], &[Sq::E7, Sq::H6, Sq::F6], &[Sq::F7, Sq::G6]];


pub fn add_promotions(pawn_orig: Square, pawn_dest: Square, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Knight);
    *index += 1;
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Bishop);
    *index += 1;
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Rook);
    *index += 1;
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Queen);
    *index += 1;
}

pub fn move_dest_empty_or_capture(board: &Position, side_to_move: Color, piece_dest: Square) -> bool { // basically cannot capture own pieces. Maybe move to board
    let piece_at_dest = board.at_sq(piece_dest);
    (piece_at_dest == Piece::NoPiece) || (piece_at_dest.color() != side_to_move)
}

pub fn play_all_possible_to_depth(curr_depth: usize, max_depth: usize, counter: &mut u32, rec_counter: &mut u32, board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, data: &mut Vec<(String, u32)>) {
    let start_index = *index;
    //generate_legal_moves(board, move_list, index);
    let mut undo_info: UndoMoveInfo;
    for i in start_index..*index {
        if curr_depth == 0 {
            *rec_counter = 0;
        }
        // if *counter > 8287000 {println!("Before do move: {}, we have: {}", move_list[i].to_string(), board.to_fen());}
        //println!("Before do move: {}, we have: {}", move_list[i].to_string(), board.to_fen());
        //let before = board.to_fen();
        let undo_info = board.do_move(move_list[i]);
        //println!("After do move: {}, we have: {}", move_list[i].to_string(), board.to_fen());
        // if *counter > 8287000 {println!("After do move: {}, we have: {}", move_list[i].to_string(), board.to_fen());}
        if curr_depth < max_depth - 1 {
            //let before = board.to_fen();
            play_all_possible_to_depth(curr_depth + 1, max_depth, counter, rec_counter, board, move_list, index, data);
            /*if before != board.to_fen() {
                println!("Before: {}, After: {}", before, board.to_fen());
            }*/
        } else {
            *counter += 1;
            *rec_counter += 1;
        }
        if curr_depth == 0 {
            // println!("{}, {}", move_list[i].to_string(), *rec_counter);
            data.push((move_list[i].to_string(), *rec_counter));
        }
        // if *counter > 8287000  {println!("Before undo move: {}, we have: {}", undo_info.get_cmove().to_string(), board.to_fen());}
        //println!("Before undo move: {}, we have: {}", undo_info.get_cmove().to_string(), board.to_fen());
        board.undo_move(undo_info);
        /*if before != board.to_fen() {
            println!("Before: {}, After: {}", before, board.to_fen());
            println!("Move: {}", move_list[i].to_string());
            panic!();
        }*/
        //println!("Undid move: {}, resulting in: {}", undo_info.get_cmove().to_string(), board.to_fen());
        // if *counter > 8287000 { println!("Undid move: {}, resulting in: {}", undo_info.get_cmove().to_string(), board.to_fen());}
    }
    *index = start_index;
}



#[cfg(test)]
mod tests {

use super::*;

    #[test]
    fn test_king_moves_center() {
        let a = Position::from_fen("8/6k1/8/8/8/8/1K6/8 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 8);
    }

    #[test]
    fn test_king_moves_edge() {
        let a = Position::from_fen("6k1/8/8/8/8/8/8/1K6 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 5);
    }

    #[test]
    fn test_king_moves_corner() {
        let a = Position::from_fen("7k/8/8/8/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 3);
    }

    #[test]
    fn test_king_moves_castle() {
        let a = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 7);
    }

    #[test]
    fn test_en_passant() {
        let a = Position::from_fen("8/8/8/2pP4/8/8/8/K6k w - c6 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 2);
    }

    #[test]
    fn test_rook() {
        let a = Position::from_fen("7k/8/8/3R4/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_rook_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 14);
    }

    #[test]
    fn test_bishop() {
        let a = Position::from_fen("7k/8/8/3B4/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_bishop_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 13);
    }

    #[test]
    fn test_queen() {
        let a = Position::from_fen("7k/8/8/3Q4/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_queen_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 27);
    }

    #[test]
    fn test_knight_moves() {
        
    }

    #[test]
    fn test_king_check_test() {
        let mut a = Position::from_fen("4k3/8/8/8/8/3p4/4R3/4K3 b - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 5);
    }

    #[test]
    fn test_king_not_move_into_attacked() {
        let mut a = Position::from_fen("4k3/4r3/8/8/8/8/8/5K2 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 3);
    }
    
    #[test]
    fn test_pin() {
        let mut a = Position::from_fen("4k3/4r3/8/8/8/8/4R3/4K3 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 9);
    }

    #[test]
    fn test_black_pawn_capture() {
        let mut a = Position::from_fen("4k3/8/8/1p6/2P5/8/8/4K3 b - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_all_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 7);
    }

    #[test]
    fn test_position_legal_move_count_1() {
        let mut a = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 20);
    }

    #[test]
    fn test_position_legal_move_count_2() {
        let mut a = Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 48);
    }

    #[test]
    fn test_position_legal_move_count_3() {
        let mut a = Position::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 14);
    }

    #[test]
    fn test_position_legal_move_count_4() {
        let mut a = Position::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 6);
    }

    #[test]
    fn test_position_legal_move_count_5() {
        let mut a = Position::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }
        assert!(index == 44);
    }

    #[test]
    fn test_position_legal_move_count_6() {
        let mut a = Position::from_fen("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        //generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 46);
    }

    #[test]
    fn test_undo() {
        let mut a = Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
        let move_1 = Move::from_string(&mut a, "a2a4".to_string());
        let move_2 = Move::from_string(&mut a, "e1d1".to_string());
        let mut undo_move_info = a.do_move(move_1);
        a.undo_move(undo_move_info);
        undo_move_info = a.do_move(move_2);
        a.undo_move(undo_move_info);
        assert!(a.get_castling_rights() == CastlingRights::AnyCastling);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
    }

    #[test]
    fn test_Startpos_depth_5() {
        let mut a = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut played_moves: Vec<UndoMoveInfo> = Vec::with_capacity(8);
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        play_all_possible_to_depth(0, 5, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data);
        println!("Total moves: {}", counter);
        /*data.sort();
        for i in data {
            println!("{}, {}", i.0, i.1);
        }*/
        assert!(counter == 4865609);
    }

    #[test]
    fn test_complicated_depth_4() { // r3k2r/p1ppqpb1/bn2pnp1/3PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R b KQkq a3 0 1
        let mut a = Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R b KQkq a3 0 1");
        // a.do_move(Move::from_string("a1b1".to_string()));
        //a.do_move(Move::from_string("h3g2".to_string()));
        //a.do_move(Move::from_string("a2a3".to_string()));
        //println!("{}", a.to_fen());
        //a.do_move(Move::from_string("g2h1b".to_string()));
        //println!("{}", a.to_fen());
        let mut played_moves: Vec<UndoMoveInfo> = Vec::with_capacity(8);
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        play_all_possible_to_depth(0, 4, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data);
        /*println!("Total moves: {}", counter);
        data.sort();
        for i in data {
            println!("{}, {}", i.0, i.1);
        }*/
        assert!(counter == 4387586);  // max_depth = 4
        // assert!(counter == 183872225); // max_depth = 5
    }

    #[test]
    pub fn test_checkmate() {
        let mut a = Position::from_fen("r3k3/8/8/8/8/8/3PPP2/4K3 b q - 0 1");
        // a.do_move(Move::from_string("a1b1".to_string()));
        //a.do_move(Move::from_string("h3g2".to_string()));
        //a.do_move(Move::from_string("a2a3".to_string()));
        //println!("{}", a.to_fen());
        //a.do_move(Move::from_string("g2h1b".to_string()));
        //println!("{}", a.to_fen());
        let mut played_moves: Vec<UndoMoveInfo> = Vec::with_capacity(8);
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        play_all_possible_to_depth(0, 4, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data);
        println!("Total moves: {}", counter);
        data.sort();
        for i in data {
            println!("{}, {}", i.0, i.1);
        }
        assert!(counter == 16172);
    }

    #[test]
    pub fn test_undo_2() {
        let mut board = Position::from_fen("r3k2r/p1ppqpb1/1n2pnp1/1b1PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R w KQkq - 1 2");
        let move_1 = Move::from_string(&mut board,  "g2g3".to_string());
        println!("{}", board.to_fen());
        let undo_move_info = board.do_move(move_1);
        println!("Moved {}", move_1.to_string());
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //generate_legal_moves(&mut board, &mut move_list, &mut index);
        println!("{}", index);
        println!("{}", board.to_fen());
        board.undo_move(undo_move_info);
        println!("{}", board.to_fen());
    }

    #[test]
    pub fn zobrist() {
        let mut a = Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
        let move_1 = Move::from_string(&mut a, "a2a3".to_string());
        //let move_2 = Move::from_string(&mut a, "e1d1".to_string());
        
        let hash = a.get_hash();
        let mut undo_move_info = a.do_move(move_1);
        a.undo_move(undo_move_info);
        //undo_move_info = a.do_move(move_2);
        //a.undo_move(undo_move_info);
        assert!(a.get_hash() == hash);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
    }
}