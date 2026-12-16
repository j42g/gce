use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;


pub const MOVE_ARRAY_SIZE: usize = 4096;
pub const KING_MOVES: [&[Square]; 64] = [&[Sq::A2, Sq::B1, Sq::B2], &[Sq::A1, Sq::A2, Sq::B2, Sq::C1, Sq::C2], &[Sq::B1, Sq::B2, Sq::C2, Sq::D1, Sq::D2], &[Sq::C1, Sq::C2, Sq::D2, Sq::E1, Sq::E2], &[Sq::D1, Sq::D2, Sq::E2, Sq::F1, Sq::F2], &[Sq::E1, Sq::E2, Sq::F2, Sq::G1, Sq::G2], &[Sq::F1, Sq::F2, Sq::G2, Sq::H1, Sq::H2], &[Sq::G1, Sq::G2, Sq::H2], &[Sq::A1, Sq::A3, Sq::B1, Sq::B2, Sq::B3], &[Sq::A1, Sq::A2, Sq::A3, Sq::B1, Sq::B3, Sq::C1, Sq::C2, Sq::C3], &[Sq::B1, Sq::B2, Sq::B3, Sq::C1, Sq::C3, Sq::D1, Sq::D2, Sq::D3], &[Sq::C1, Sq::C2, Sq::C3, Sq::D1, Sq::D3, Sq::E1, Sq::E2, Sq::E3], &[Sq::D1, Sq::D2, Sq::D3, Sq::E1, Sq::E3, Sq::F1, Sq::F2, Sq::F3], &[Sq::E1, Sq::E2, Sq::E3, Sq::F1, Sq::F3, Sq::G1, Sq::G2, Sq::G3], &[Sq::F1, Sq::F2, Sq::F3, Sq::G1, Sq::G3, Sq::H1, Sq::H2, Sq::H3], &[Sq::G1, Sq::G2, Sq::G3, Sq::H1, Sq::H3], &[Sq::A2, Sq::A4, Sq::B2, Sq::B3, Sq::B4], &[Sq::A2, Sq::A3, Sq::A4, Sq::B2, Sq::B4, Sq::C2, Sq::C3, Sq::C4], &[Sq::B2, Sq::B3, Sq::B4, Sq::C2, Sq::C4, Sq::D2, Sq::D3, Sq::D4], &[Sq::C2, Sq::C3, Sq::C4, Sq::D2, Sq::D4, Sq::E2, Sq::E3, Sq::E4], &[Sq::D2, Sq::D3, Sq::D4, Sq::E2, Sq::E4, Sq::F2, Sq::F3, Sq::F4], &[Sq::E2, Sq::E3, Sq::E4, Sq::F2, Sq::F4, Sq::G2, Sq::G3, Sq::G4], &[Sq::F2, Sq::F3, Sq::F4, Sq::G2, Sq::G4, Sq::H2, Sq::H3, Sq::H4], &[Sq::G2, Sq::G3, Sq::G4, Sq::H2, Sq::H4], &[Sq::A3, Sq::A5, Sq::B3, Sq::B4, Sq::B5], &[Sq::A3, Sq::A4, Sq::A5, Sq::B3, Sq::B5, Sq::C3, Sq::C4, Sq::C5], &[Sq::B3, Sq::B4, Sq::B5, Sq::C3, Sq::C5, Sq::D3, Sq::D4, Sq::D5], &[Sq::C3, Sq::C4, Sq::C5, Sq::D3, Sq::D5, Sq::E3, Sq::E4, Sq::E5], &[Sq::D3, Sq::D4, Sq::D5, Sq::E3, Sq::E5, Sq::F3, Sq::F4, Sq::F5], &[Sq::E3, Sq::E4, Sq::E5, Sq::F3, Sq::F5, Sq::G3, Sq::G4, Sq::G5], &[Sq::F3, Sq::F4, Sq::F5, Sq::G3, Sq::G5, Sq::H3, Sq::H4, Sq::H5], &[Sq::G3, Sq::G4, Sq::G5, Sq::H3, Sq::H5], &[Sq::A4, Sq::A6, Sq::B4, Sq::B5, Sq::B6], &[Sq::A4, Sq::A5, Sq::A6, Sq::B4, Sq::B6, Sq::C4, Sq::C5, Sq::C6], &[Sq::B4, Sq::B5, Sq::B6, Sq::C4, Sq::C6, Sq::D4, Sq::D5, Sq::D6], &[Sq::C4, Sq::C5, Sq::C6, Sq::D4, Sq::D6, Sq::E4, Sq::E5, Sq::E6], &[Sq::D4, Sq::D5, Sq::D6, Sq::E4, Sq::E6, Sq::F4, Sq::F5, Sq::F6], &[Sq::E4, Sq::E5, Sq::E6, Sq::F4, Sq::F6, Sq::G4, Sq::G5, Sq::G6], &[Sq::F4, Sq::F5, Sq::F6, Sq::G4, Sq::G6, Sq::H4, Sq::H5, Sq::H6], &[Sq::G4, Sq::G5, Sq::G6, Sq::H4, Sq::H6], &[Sq::A5, Sq::A7, Sq::B5, Sq::B6, Sq::B7], &[Sq::A5, Sq::A6, Sq::A7, Sq::B5, Sq::B7, Sq::C5, Sq::C6, Sq::C7], &[Sq::B5, Sq::B6, Sq::B7, Sq::C5, Sq::C7, Sq::D5, Sq::D6, Sq::D7], &[Sq::C5, Sq::C6, Sq::C7, Sq::D5, Sq::D7, Sq::E5, Sq::E6, Sq::E7], &[Sq::D5, Sq::D6, Sq::D7, Sq::E5, Sq::E7, Sq::F5, Sq::F6, Sq::F7], &[Sq::E5, Sq::E6, Sq::E7, Sq::F5, Sq::F7, Sq::G5, Sq::G6, Sq::G7], &[Sq::F5, Sq::F6, Sq::F7, Sq::G5, Sq::G7, Sq::H5, Sq::H6, Sq::H7], &[Sq::G5, Sq::G6, Sq::G7, Sq::H5, Sq::H7], &[Sq::A6, Sq::A8, Sq::B6, Sq::B7, Sq::B8], &[Sq::A6, Sq::A7, Sq::A8, Sq::B6, Sq::B8, Sq::C6, Sq::C7, Sq::C8], &[Sq::B6, Sq::B7, Sq::B8, Sq::C6, Sq::C8, Sq::D6, Sq::D7, Sq::D8], &[Sq::C6, Sq::C7, Sq::C8, Sq::D6, Sq::D8, Sq::E6, Sq::E7, Sq::E8], &[Sq::D6, Sq::D7, Sq::D8, Sq::E6, Sq::E8, Sq::F6, Sq::F7, Sq::F8], &[Sq::E6, Sq::E7, Sq::E8, Sq::F6, Sq::F8, Sq::G6, Sq::G7, Sq::G8], &[Sq::F6, Sq::F7, Sq::F8, Sq::G6, Sq::G8, Sq::H6, Sq::H7, Sq::H8], &[Sq::G6, Sq::G7, Sq::G8, Sq::H6, Sq::H8], &[Sq::A7, Sq::B7, Sq::B8], &[Sq::A7, Sq::A8, Sq::B7, Sq::C7, Sq::C8], &[Sq::B7, Sq::B8, Sq::C7, Sq::D7, Sq::D8], &[Sq::C7, Sq::C8, Sq::D7, Sq::E7, Sq::E8], &[Sq::D7, Sq::D8, Sq::E7, Sq::F7, Sq::F8], &[Sq::E7, Sq::E8, Sq::F7, Sq::G7, Sq::G8], &[Sq::F7, Sq::F8, Sq::G7, Sq::H7, Sq::H8], &[Sq::G7, Sq::G8, Sq::H7]];

pub(crate) fn generate_king_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let king_orig = board.get_sq_of( if side_to_move == Color::White {Piece::WKing} else {Piece::BKing})[0];

    // normal moves
    for king_dest in KING_MOVES[king_orig.index()] {
        if move_dest_empty_or_capture(board, side_to_move, *king_dest) {
            move_list[*index] = Move::make_move(king_orig, *king_dest);
            *index += 1;
        }
    }

    // castling
    let rights = board.get_castling_rights() as u8;
    match side_to_move {
        Color::White => {
            if rights & (CastlingRights::WhiteOO as u8) == 0b0001 { // white kingside
                if board.at_sq(Sq::F1) == Piece::NoPiece && board.at_sq(Sq::G1) == Piece::NoPiece {
                    move_list[*index] = Move::make_move_castling(king_orig, Sq::G1);
                    *index += 1;
                }
            }
            if rights & (CastlingRights::WhiteOOO as u8) == 0b0010 { // white queenside
                if board.at_sq(Sq::B1) == Piece::NoPiece && board.at_sq(Sq::C1) == Piece::NoPiece && board.at_sq(Sq::D1) == Piece::NoPiece {
                    move_list[*index] = Move::make_move_castling(king_orig, Sq::C1);
                    *index += 1;
                }
            }
        }, 
        Color::Black => {
            if rights & (CastlingRights::BlackOO as u8) == 0b0100 { // black kingside
                if board.at_sq(Sq::F8) == Piece::NoPiece && board.at_sq(Sq::G8) == Piece::NoPiece {
                    move_list[*index] = Move::make_move_castling(king_orig, Sq::G8);
                    *index += 1;
                }
            }
            if rights & (CastlingRights::BlackOOO as u8) == 0b1000 { // black queenside
                if board.at_sq(Sq::B8) == Piece::NoPiece && board.at_sq(Sq::C8) == Piece::NoPiece && board.at_sq(Sq::D8) == Piece::NoPiece {
                    move_list[*index] = Move::make_move_castling(king_orig, Sq::C8);
                    *index += 1;
                }
            }
        }
    }
}

pub(crate) fn generate_pawn_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let pawn_pos;
    let direction;
    let prom_rank;
    let two_move;
    match side_to_move {
        Color::White => {
            pawn_pos = board.get_sq_of(Piece::WPawn);
            direction = Direction::North;
            prom_rank = Rank::Rank7;
            two_move = Rank::Rank2;

        }
        Color::Black => {
            pawn_pos = board.get_sq_of(Piece::BPawn);
            direction = Direction::South;
            prom_rank = Rank::Rank2;
            two_move = Rank::Rank7;
        }
    }
    let mut pawn_dest;
    let mut piece_at_dest;
    for pawn_orig in pawn_pos {
        if pawn_orig.get_rank() == prom_rank { // promotions
            pawn_dest = pawn_orig.add(direction);
            if board.at_sq(pawn_dest) as u16 == Piece::NoPiece as u16 { // move forward
                add_promotions(pawn_orig, pawn_dest, move_list, index);
            }
            if pawn_orig.get_file() != File::HFile { // right capture for white / left for black
                pawn_dest = pawn_orig.add(direction).add(Direction::East);
                piece_at_dest = board.at_sq(pawn_dest);

                if piece_at_dest != Piece::NoPiece && piece_at_dest.color() != side_to_move {
                    add_promotions(pawn_orig, pawn_dest, move_list, index);
                }
            }
            if pawn_orig.get_file() != File::AFile { // left capture for white / right for black
                pawn_dest = pawn_orig.add(direction).add(Direction::West);
                piece_at_dest = board.at_sq(pawn_dest);

                if piece_at_dest != Piece::NoPiece && piece_at_dest.color() != side_to_move {
                    add_promotions(pawn_orig, pawn_dest, move_list, index);
                }
            }
        } else { // not about to promote
            pawn_dest = pawn_orig.add(direction);
            piece_at_dest = board.at_sq(pawn_dest);
            if piece_at_dest == Piece::NoPiece { // can move 1 forward
                move_list[*index] = Move::make_move(pawn_orig, pawn_dest);
                *index += 1;
                if pawn_orig.get_rank() == two_move { // are we on first pawn line
                    pawn_dest = pawn_dest.add(direction);
                    // piece_at_dest = board.at_sq(pawn_dest);
                    if board.at_sq(pawn_dest) == Piece::NoPiece {
                        move_list[*index] = Move::make_move(pawn_orig, pawn_dest);
                        *index += 1;
                    }
                }
            }
            // captures
            if pawn_orig.get_file() != File::HFile { // right capture for white / left for black
                pawn_dest = pawn_orig.add(direction).add(Direction::East);
                piece_at_dest = board.at_sq(pawn_dest);

                if piece_at_dest != Piece::NoPiece && piece_at_dest.color() != side_to_move {
                    move_list[*index] = Move::make_move(pawn_orig, pawn_dest);
                    *index += 1;
                }
            }
            if pawn_orig.get_file() != File::AFile { // left capture for white / right for black
                pawn_dest = pawn_orig.add(direction).add(Direction::West);
                piece_at_dest = board.at_sq(pawn_dest);

                if piece_at_dest != Piece::NoPiece && piece_at_dest.color() != side_to_move {
                     move_list[*index] = Move::make_move(pawn_orig, pawn_dest);
                    *index += 1;
                }
            }
        }
    }

    let ep_sq = board.get_ep_sq();
    if ep_sq != Square::NONE { 
        if ep_sq.get_file() != File::AFile { // right capture for white / left for black
            pawn_dest = ep_sq.sub(direction).add(Direction::West); // pawn_dest acts as a origin here
            if board.at_sq(pawn_dest).piecetype() == PieceType::Pawn {
                if (side_to_move == Color::White && board.at_sq(pawn_dest) == Piece::WPawn) || (side_to_move == Color::Black && board.at_sq(pawn_dest) == Piece::BPawn) {
                    move_list[*index] = Move::make_move_enpassant(pawn_dest, ep_sq);
                    *index += 1;
                }
            }
        }
        if ep_sq.get_file() != File::HFile { //  left capture for white / right for black
            pawn_dest = ep_sq.sub(direction).add(Direction::East);  // pawn_dest acts as a origin here
                if (side_to_move == Color::White && board.at_sq(pawn_dest) == Piece::WPawn) || (side_to_move == Color::Black && board.at_sq(pawn_dest) == Piece::BPawn) {
                    move_list[*index] = Move::make_move_enpassant(pawn_dest, ep_sq);
                    *index += 1;
                }
        }
    }
}

fn add_promotions(pawn_orig: Square, pawn_dest: Square, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Knight);
    *index += 1;
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Bishop);
    *index += 1;
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Rook);
    *index += 1;
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Queen);
    *index += 1;
}

pub const KNIGHT_MOVES: [&[Square]; 64] = [&[Sq::C2, Sq::B3], &[Sq::D2, Sq::C3, Sq::A3], &[Sq::E2, Sq::A2, Sq::D3, Sq::B3], &[Sq::F2, Sq::B2, Sq::E3, Sq::C3], &[Sq::G2, Sq::C2, Sq::F3, Sq::D3], &[Sq::H2, Sq::D2, Sq::G3, Sq::E3], &[Sq::E2, Sq::H3, Sq::F3], &[Sq::F2, Sq::G3], &[Sq::C3, Sq::C1, Sq::B4], &[Sq::D3, Sq::D1, Sq::C4, Sq::A4], &[Sq::E3, Sq::E1, Sq::A3, Sq::A1, Sq::D4, Sq::B4], &[Sq::F3, Sq::F1, Sq::B3, Sq::B1, Sq::E4, Sq::C4], &[Sq::G3, Sq::G1, Sq::C3, Sq::C1, Sq::F4, Sq::D4], &[Sq::H3, Sq::H1, Sq::D3, Sq::D1, Sq::G4, Sq::E4], &[Sq::E3, Sq::E1, Sq::H4, Sq::F4], &[Sq::F3, Sq::F1, Sq::G4], &[Sq::C4, Sq::C2, Sq::B5, Sq::B1], &[Sq::D4, Sq::D2, Sq::C5, Sq::A5, Sq::C1, Sq::A1], &[Sq::E4, Sq::E2, Sq::A4, Sq::A2, Sq::D5, Sq::B5, Sq::D1, Sq::B1], &[Sq::F4, Sq::F2, Sq::B4, Sq::B2, Sq::E5, Sq::C5, Sq::E1, Sq::C1], &[Sq::G4, Sq::G2, Sq::C4, Sq::C2, Sq::F5, Sq::D5, Sq::F1, Sq::D1], &[Sq::H4, Sq::H2, Sq::D4, Sq::D2, Sq::G5, Sq::E5, Sq::G1, Sq::E1], &[Sq::E4, Sq::E2, Sq::H5, Sq::F5, Sq::H1, Sq::F1], &[Sq::F4, Sq::F2, Sq::G5, Sq::G1], &[Sq::C5, Sq::C3, Sq::B6, Sq::B2], &[Sq::D5, Sq::D3, Sq::C6, Sq::A6, Sq::C2, Sq::A2], &[Sq::E5, Sq::E3, Sq::A5, Sq::A3, Sq::D6, Sq::B6, Sq::D2, Sq::B2], &[Sq::F5, Sq::F3, Sq::B5, Sq::B3, Sq::E6, Sq::C6, Sq::E2, Sq::C2], &[Sq::G5, Sq::G3, Sq::C5, Sq::C3, Sq::F6, Sq::D6, Sq::F2, Sq::D2], &[Sq::H5, Sq::H3, Sq::D5, Sq::D3, Sq::G6, Sq::E6, Sq::G2, Sq::E2], &[Sq::E5, Sq::E3, Sq::H6, Sq::F6, Sq::H2, Sq::F2], &[Sq::F5, Sq::F3, Sq::G6, Sq::G2], &[Sq::C6, Sq::C4, Sq::B7, Sq::B3], &[Sq::D6, Sq::D4, Sq::C7, Sq::A7, Sq::C3, Sq::A3], &[Sq::E6, Sq::E4, Sq::A6, Sq::A4, Sq::D7, Sq::B7, Sq::D3, Sq::B3], &[Sq::F6, Sq::F4, Sq::B6, Sq::B4, Sq::E7, Sq::C7, Sq::E3, Sq::C3], &[Sq::G6, Sq::G4, Sq::C6, Sq::C4, Sq::F7, Sq::D7, Sq::F3, Sq::D3], &[Sq::H6, Sq::H4, Sq::D6, Sq::D4, Sq::G7, Sq::E7, Sq::G3, Sq::E3], &[Sq::E6, Sq::E4, Sq::H7, Sq::F7, Sq::H3, Sq::F3], &[Sq::F6, Sq::F4, Sq::G7, Sq::G3], &[Sq::C7, Sq::C5, Sq::B8, Sq::B4], &[Sq::D7, Sq::D5, Sq::C8, Sq::A8, Sq::C4, Sq::A4], &[Sq::E7, Sq::E5, Sq::A7, Sq::A5, Sq::D8, Sq::B8, Sq::D4, Sq::B4], &[Sq::F7, Sq::F5, Sq::B7, Sq::B5, Sq::E8, Sq::C8, Sq::E4, Sq::C4], &[Sq::G7, Sq::G5, Sq::C7, Sq::C5, Sq::F8, Sq::D8, Sq::F4, Sq::D4], &[Sq::H7, Sq::H5, Sq::D7, Sq::D5, Sq::G8, Sq::E8, Sq::G4, Sq::E4], &[Sq::E7, Sq::E5, Sq::H8, Sq::F8, Sq::H4, Sq::F4], &[Sq::F7, Sq::F5, Sq::G8, Sq::G4], &[Sq::C8, Sq::C6, Sq::B5], &[Sq::D8, Sq::D6, Sq::C5, Sq::A5], &[Sq::E8, Sq::E6, Sq::A8, Sq::A6, Sq::D5, Sq::B5], &[Sq::F8, Sq::F6, Sq::B8, Sq::B6, Sq::E5, Sq::C5], &[Sq::G8, Sq::G6, Sq::C8, Sq::C6, Sq::F5, Sq::D5], &[Sq::H8, Sq::H6, Sq::D8, Sq::D6, Sq::G5, Sq::E5], &[Sq::E8, Sq::E6, Sq::H5, Sq::F5], &[Sq::F8, Sq::F6, Sq::G5], &[Sq::C7, Sq::B6], &[Sq::D7, Sq::C6, Sq::A6], &[Sq::E7, Sq::A7, Sq::D6, Sq::B6], &[Sq::F7, Sq::B7, Sq::E6, Sq::C6], &[Sq::G7, Sq::C7, Sq::F6, Sq::D6], &[Sq::H7, Sq::D7, Sq::G6, Sq::E6], &[Sq::E7, Sq::H6, Sq::F6], &[Sq::F7, Sq::G6]];

pub(crate) fn generate_knight_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let knight_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WKnight} else {Piece::BKnight});
    for knight_orig in knight_pos {
        for knight_dest in KNIGHT_MOVES[knight_orig.index()] {
            if move_dest_empty_or_capture(board, side_to_move, *knight_dest) {
                move_list[*index] = Move::make_move(knight_orig, *knight_dest);
                *index += 1;
            }
        }
    }
}

pub(crate) fn generate_rook_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let rook_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WRook} else {Piece::BRook});
    let mut curr_pos_i8;
    let mut dest_sq;
    for rook_orig in rook_pos {
        for direction in Direction::DIRECTIONS_ROOK_I8 {
            curr_pos_i8 = rook_orig.to_i8();
            loop {
                if (direction == Direction::North as i8 && curr_pos_i8 > 55)  // edge of board testing
                    || (direction == Direction::East as i8 && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                    || (direction == Direction::South as i8 && curr_pos_i8 < 8)
                    || (direction == Direction::West as i8 && curr_pos_i8 & 0x7 == 0) {
                    break;
                } 
                curr_pos_i8 += direction;
                dest_sq = Square::from_i8(curr_pos_i8);
                if board.at_sq(dest_sq) == Piece::NoPiece {
                    move_list[*index] = Move::make_move(rook_orig, dest_sq);
                    *index += 1;
                } else {
                    if board.at_sq(dest_sq).color() != side_to_move {
                        move_list[*index] = Move::make_move(rook_orig, dest_sq);
                        *index += 1; 
                    }
                    break;
                }
            }
        }
    }
}

pub(crate) fn generate_bishop_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let bishop_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WBishop} else {Piece::BBishop});
    let mut curr_pos_i8;
    let mut dest_sq;
    for bishop_orig in bishop_pos {
        for direction in Direction::DIRECTIONS_BISHOP_I8 {
            curr_pos_i8 = bishop_orig.to_i8();
            loop {
                if ((direction == Direction::NorthEast as i8  || direction == Direction::NorthWest as i8) && curr_pos_i8 > 55)  // edge of board testing
                    || ((direction == Direction::NorthEast as i8  || direction == Direction::SouthEast as i8) && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                    || ((direction == Direction::SouthEast as i8  || direction == Direction::SouthWest as i8) && curr_pos_i8 < 8)
                    || ((direction == Direction::NorthWest as i8  || direction == Direction::SouthWest as i8) && curr_pos_i8 & 0x7 == 0) {
                    break;
                } 
                curr_pos_i8 += direction;
                dest_sq = Square::from_i8(curr_pos_i8);
                if board.at_sq(dest_sq) == Piece::NoPiece {
                    move_list[*index] = Move::make_move(bishop_orig, dest_sq);
                    *index += 1;
                } else {
                    if board.at_sq(dest_sq).color() != side_to_move {
                        move_list[*index] = Move::make_move(bishop_orig, dest_sq);
                        *index += 1;
                    }
                    break;
                }
            }
        }
    }
}

pub(crate) fn generate_queen_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let queen_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WQueen} else {Piece::BQueen});
    let mut curr_pos_i8;
    let mut dest_sq;
    for queen_orig in queen_pos {
        for direction in Direction::DIRECTIONS_QUEEN_I8 {
            curr_pos_i8 = queen_orig.to_i8();
            loop {
                if (direction == Direction::North as i8 && curr_pos_i8 > 55)  // edge of board testing
                    || (direction == Direction::East as i8 && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                    || (direction == Direction::South as i8 && curr_pos_i8 < 8)
                    || (direction == Direction::West as i8 && curr_pos_i8 & 0x7 == 0)
                    || ((direction == Direction::NorthEast as i8  || direction == Direction::NorthWest as i8) && curr_pos_i8 > 55)  // edge of board testing
                    || ((direction == Direction::NorthEast as i8  || direction == Direction::SouthEast as i8) && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                    || ((direction == Direction::SouthEast as i8  || direction == Direction::SouthWest as i8) && curr_pos_i8 < 8)
                    || ((direction == Direction::NorthWest as i8  || direction == Direction::SouthWest as i8) && curr_pos_i8 & 0x7 == 0) {
                    break;
                } 
                curr_pos_i8 += direction;
                dest_sq = Square::from_i8(curr_pos_i8);
                if board.at_sq(dest_sq) == Piece::NoPiece {
                    move_list[*index] = Move::make_move(queen_orig, dest_sq);
                    *index += 1;
                } else {
                    if board.at_sq(dest_sq).color() != side_to_move {
                        move_list[*index] = Move::make_move(queen_orig, dest_sq);
                        *index += 1;
                    }
                    break;
                }
            }
        }
    }
}

pub(crate) fn generate_all_moves(board: &NormalBoard, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    let start = *index;
    let side_to_move = board.side_to_move();
    generate_pawn_moves(board, side_to_move, move_list, index);
    generate_knight_moves(board, side_to_move, move_list, index);
    generate_bishop_moves(board, side_to_move, move_list, index);
    generate_rook_moves(board, side_to_move, move_list, index);
    generate_queen_moves(board, side_to_move, move_list, index);
    generate_king_moves(board, side_to_move, move_list, index);
}

pub(crate) fn generate_legal_moves(board: &mut NormalBoard, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
    //let not_side_to_move = if side_to_move == Color::White {Color::Black} else {Color::White};
    let start_index = *index;
    generate_all_moves(board, move_list, index);
    let king = if board.side_to_move() == Color::White {Piece::WKing} else {Piece::BKing};
    let mut write_index = start_index;
    let mut undo_move_info;
    for read_index in start_index..*index {
        if move_list[read_index].movetype() == MoveType::Castling {
            match move_list[read_index] {
                Move::WHITE_KINGSIDE_CASTLE => {
                    if !board.is_attacked(Sq::E1, Color::Black) && !board.is_attacked(Sq::F1, Color::Black) && !board.is_attacked(Sq::G1, Color::Black) {
                        move_list[write_index] = Move::WHITE_KINGSIDE_CASTLE;
                        write_index += 1;
                    }
                }
                Move::WHITE_QUEENSIDE_CASTLE => {
                    if !board.is_attacked(Sq::C1, Color::Black) && !board.is_attacked(Sq::D1, Color::Black) && !board.is_attacked(Sq::E1, Color::Black) {
                        move_list[write_index] = Move::WHITE_QUEENSIDE_CASTLE;
                        write_index += 1;
                    }
                }
                Move::BLACK_KINGSIDE_CASTLE => {
                    if !board.is_attacked(Sq::E8, Color::White) && !board.is_attacked(Sq::F8, Color::White) && !board.is_attacked(Sq::G8, Color::White) {
                        move_list[write_index] = Move::BLACK_KINGSIDE_CASTLE;
                        write_index += 1;
                    }
                }
                Move::BLACK_QUEENSIDE_CASTLE => {
                    if !board.is_attacked(Sq::C8, Color::White) && !board.is_attacked(Sq::D8, Color::White) && !board.is_attacked(Sq::E8, Color::White) {
                        move_list[write_index] = Move::BLACK_QUEENSIDE_CASTLE;
                        write_index += 1;
                    }
                }
                _ => panic!("In castling branch without being a castle, {}, type: {}", move_list[read_index].to_string(), move_list[read_index].movetype() as u16)
            }
            continue;
        }
        undo_move_info = board.do_move(move_list[read_index]);
        let king_sq = board.get_sq_of(king)[0];
        if !board.is_attacked(king_sq, board.side_to_move()) {
            move_list[write_index] = move_list[read_index];
            write_index += 1;
        }
        board.undo_move(undo_move_info);
    }
    *index = write_index;
}

fn move_dest_empty_or_capture(board: &NormalBoard, side_to_move: Color, piece_dest: Square) -> bool { // basically cannot capture own pieces. Maybe move to board
    let piece_at_dest = board.at_sq(piece_dest);
    (piece_at_dest == Piece::NoPiece) || (piece_at_dest.color() != side_to_move)
}

pub fn play_all_possible_to_depth(curr_depth: usize, max_depth: usize, counter: &mut u32, rec_counter: &mut u32, board: &mut NormalBoard, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, data: &mut Vec<(String, u32)>) {
    let start_index = *index;
    generate_legal_moves(board, move_list, index);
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
        let a = NormalBoard::from_fen("8/6k1/8/8/8/8/1K6/8 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 8);
    }

    #[test]
    fn test_king_moves_edge() {
        let a = NormalBoard::from_fen("6k1/8/8/8/8/8/8/1K6 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 5);
    }

    #[test]
    fn test_king_moves_corner() {
        let a = NormalBoard::from_fen("7k/8/8/8/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 3);
    }

    #[test]
    fn test_king_moves_castle() {
        let a = NormalBoard::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_king_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 7);
    }

    #[test]
    fn test_en_passant() {
        let a = NormalBoard::from_fen("8/8/8/2pP4/8/8/8/K6k w - c6 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 2);
    }

    #[test]
    fn test_rook() {
        let a = NormalBoard::from_fen("7k/8/8/3R4/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_rook_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 14);
    }

    #[test]
    fn test_bishop() {
        let a = NormalBoard::from_fen("7k/8/8/3B4/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_bishop_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 13);
    }

    #[test]
    fn test_queen() {
        let a = NormalBoard::from_fen("7k/8/8/3Q4/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_queen_moves(&a, a.side_to_move(), &mut movelist, &mut index);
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
        let mut a = NormalBoard::from_fen("4k3/8/8/8/8/3p4/4R3/4K3 b - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 5);
    }

    #[test]
    fn test_king_not_move_into_attacked() {
        let mut a = NormalBoard::from_fen("4k3/4r3/8/8/8/8/8/5K2 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 3);
    }
    
    #[test]
    fn test_pin() {
        let mut a = NormalBoard::from_fen("4k3/4r3/8/8/8/8/4R3/4K3 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 9);
    }

    #[test]
    fn test_black_pawn_capture() {
        let mut a = NormalBoard::from_fen("4k3/8/8/1p6/2P5/8/8/4K3 b - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_all_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 7);
    }

    #[test]
    fn test_position_legal_move_count_1() {
        let mut a = NormalBoard::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 20);
    }

    #[test]
    fn test_position_legal_move_count_2() {
        let mut a = NormalBoard::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 48);
    }

    #[test]
    fn test_position_legal_move_count_3() {
        let mut a = NormalBoard::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 14);
    }

    #[test]
    fn test_position_legal_move_count_4() {
        let mut a = NormalBoard::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 6);
    }

    #[test]
    fn test_position_legal_move_count_5() {
        let mut a = NormalBoard::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }
        assert!(index == 44);
    }

    #[test]
    fn test_position_legal_move_count_6() {
        let mut a = NormalBoard::from_fen("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10");
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let side_to_move = a.side_to_move();
        generate_legal_moves(&mut a, &mut movelist, &mut index);
        /*println!("{}", index);
        for i in 0..index {
            println!("{}", Move::to_string(movelist[i]));
        }*/
        assert!(index == 46);
    }

    #[test]
    fn test_undo() {
        let mut a = NormalBoard::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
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
        let mut a = NormalBoard::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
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
        let mut a = NormalBoard::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R b KQkq a3 0 1");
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
        let mut a = NormalBoard::from_fen("r3k3/8/8/8/8/8/3PPP2/4K3 b q - 0 1");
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
        let mut board = NormalBoard::from_fen("r3k2r/p1ppqpb1/1n2pnp1/1b1PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R w KQkq - 1 2");
        let move_1 = Move::from_string(&mut board,  "g2g3".to_string());
        println!("{}", board.to_fen());
        let undo_move_info = board.do_move(move_1);
        println!("Moved {}", move_1.to_string());
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        generate_legal_moves(&mut board, &mut move_list, &mut index);
        println!("{}", index);
        println!("{}", board.to_fen());
        board.undo_move(undo_move_info);
        println!("{}", board.to_fen());
    }

    #[test]
    pub fn zobrist() {
        let mut a = NormalBoard::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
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