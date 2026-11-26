use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;

const KING_MOVES: [&[Square]; 64] = [&[Sq::A2, Sq::B1, Sq::B2], &[Sq::A1, Sq::A2, Sq::B2, Sq::C1, Sq::C2], &[Sq::B1, Sq::B2, Sq::C2, Sq::D1, Sq::D2], &[Sq::C1, Sq::C2, Sq::D2, Sq::E1, Sq::E2], &[Sq::D1, Sq::D2, Sq::E2, Sq::F1, Sq::F2], &[Sq::E1, Sq::E2, Sq::F2, Sq::G1, Sq::G2], &[Sq::F1, Sq::F2, Sq::G2, Sq::H1, Sq::H2], &[Sq::G1, Sq::G2, Sq::H2], &[Sq::A1, Sq::A3, Sq::B1, Sq::B2, Sq::B3], &[Sq::A1, Sq::A2, Sq::A3, Sq::B1, Sq::B3, Sq::C1, Sq::C2, Sq::C3], &[Sq::B1, Sq::B2, Sq::B3, Sq::C1, Sq::C3, Sq::D1, Sq::D2, Sq::D3], &[Sq::C1, Sq::C2, Sq::C3, Sq::D1, Sq::D3, Sq::E1, Sq::E2, Sq::E3], &[Sq::D1, Sq::D2, Sq::D3, Sq::E1, Sq::E3, Sq::F1, Sq::F2, Sq::F3], &[Sq::E1, Sq::E2, Sq::E3, Sq::F1, Sq::F3, Sq::G1, Sq::G2, Sq::G3], &[Sq::F1, Sq::F2, Sq::F3, Sq::G1, Sq::G3, Sq::H1, Sq::H2, Sq::H3], &[Sq::G1, Sq::G2, Sq::G3, Sq::H1, Sq::H3], &[Sq::A2, Sq::A4, Sq::B2, Sq::B3, Sq::B4], &[Sq::A2, Sq::A3, Sq::A4, Sq::B2, Sq::B4, Sq::C2, Sq::C3, Sq::C4], &[Sq::B2, Sq::B3, Sq::B4, Sq::C2, Sq::C4, Sq::D2, Sq::D3, Sq::D4], &[Sq::C2, Sq::C3, Sq::C4, Sq::D2, Sq::D4, Sq::E2, Sq::E3, Sq::E4], &[Sq::D2, Sq::D3, Sq::D4, Sq::E2, Sq::E4, Sq::F2, Sq::F3, Sq::F4], &[Sq::E2, Sq::E3, Sq::E4, Sq::F2, Sq::F4, Sq::G2, Sq::G3, Sq::G4], &[Sq::F2, Sq::F3, Sq::F4, Sq::G2, Sq::G4, Sq::H2, Sq::H3, Sq::H4], &[Sq::G2, Sq::G3, Sq::G4, Sq::H2, Sq::H4], &[Sq::A3, Sq::A5, Sq::B3, Sq::B4, Sq::B5], &[Sq::A3, Sq::A4, Sq::A5, Sq::B3, Sq::B5, Sq::C3, Sq::C4, Sq::C5], &[Sq::B3, Sq::B4, Sq::B5, Sq::C3, Sq::C5, Sq::D3, Sq::D4, Sq::D5], &[Sq::C3, Sq::C4, Sq::C5, Sq::D3, Sq::D5, Sq::E3, Sq::E4, Sq::E5], &[Sq::D3, Sq::D4, Sq::D5, Sq::E3, Sq::E5, Sq::F3, Sq::F4, Sq::F5], &[Sq::E3, Sq::E4, Sq::E5, Sq::F3, Sq::F5, Sq::G3, Sq::G4, Sq::G5], &[Sq::F3, Sq::F4, Sq::F5, Sq::G3, Sq::G5, Sq::H3, Sq::H4, Sq::H5], &[Sq::G3, Sq::G4, Sq::G5, Sq::H3, Sq::H5], &[Sq::A4, Sq::A6, Sq::B4, Sq::B5, Sq::B6], &[Sq::A4, Sq::A5, Sq::A6, Sq::B4, Sq::B6, Sq::C4, Sq::C5, Sq::C6], &[Sq::B4, Sq::B5, Sq::B6, Sq::C4, Sq::C6, Sq::D4, Sq::D5, Sq::D6], &[Sq::C4, Sq::C5, Sq::C6, Sq::D4, Sq::D6, Sq::E4, Sq::E5, Sq::E6], &[Sq::D4, Sq::D5, Sq::D6, Sq::E4, Sq::E6, Sq::F4, Sq::F5, Sq::F6], &[Sq::E4, Sq::E5, Sq::E6, Sq::F4, Sq::F6, Sq::G4, Sq::G5, Sq::G6], &[Sq::F4, Sq::F5, Sq::F6, Sq::G4, Sq::G6, Sq::H4, Sq::H5, Sq::H6], &[Sq::G4, Sq::G5, Sq::G6, Sq::H4, Sq::H6], &[Sq::A5, Sq::A7, Sq::B5, Sq::B6, Sq::B7], &[Sq::A5, Sq::A6, Sq::A7, Sq::B5, Sq::B7, Sq::C5, Sq::C6, Sq::C7], &[Sq::B5, Sq::B6, Sq::B7, Sq::C5, Sq::C7, Sq::D5, Sq::D6, Sq::D7], &[Sq::C5, Sq::C6, Sq::C7, Sq::D5, Sq::D7, Sq::E5, Sq::E6, Sq::E7], &[Sq::D5, Sq::D6, Sq::D7, Sq::E5, Sq::E7, Sq::F5, Sq::F6, Sq::F7], &[Sq::E5, Sq::E6, Sq::E7, Sq::F5, Sq::F7, Sq::G5, Sq::G6, Sq::G7], &[Sq::F5, Sq::F6, Sq::F7, Sq::G5, Sq::G7, Sq::H5, Sq::H6, Sq::H7], &[Sq::G5, Sq::G6, Sq::G7, Sq::H5, Sq::H7], &[Sq::A6, Sq::A8, Sq::B6, Sq::B7, Sq::B8], &[Sq::A6, Sq::A7, Sq::A8, Sq::B6, Sq::B8, Sq::C6, Sq::C7, Sq::C8], &[Sq::B6, Sq::B7, Sq::B8, Sq::C6, Sq::C8, Sq::D6, Sq::D7, Sq::D8], &[Sq::C6, Sq::C7, Sq::C8, Sq::D6, Sq::D8, Sq::E6, Sq::E7, Sq::E8], &[Sq::D6, Sq::D7, Sq::D8, Sq::E6, Sq::E8, Sq::F6, Sq::F7, Sq::F8], &[Sq::E6, Sq::E7, Sq::E8, Sq::F6, Sq::F8, Sq::G6, Sq::G7, Sq::G8], &[Sq::F6, Sq::F7, Sq::F8, Sq::G6, Sq::G8, Sq::H6, Sq::H7, Sq::H8], &[Sq::G6, Sq::G7, Sq::G8, Sq::H6, Sq::H8], &[Sq::A7, Sq::B7, Sq::B8], &[Sq::A7, Sq::A8, Sq::B7, Sq::C7, Sq::C8], &[Sq::B7, Sq::B8, Sq::C7, Sq::D7, Sq::D8], &[Sq::C7, Sq::C8, Sq::D7, Sq::E7, Sq::E8], &[Sq::D7, Sq::D8, Sq::E7, Sq::F7, Sq::F8], &[Sq::E7, Sq::E8, Sq::F7, Sq::G7, Sq::G8], &[Sq::F7, Sq::F8, Sq::G7, Sq::H7, Sq::H8], &[Sq::G7, Sq::G8, Sq::H7]];

pub(crate) fn generate_king_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
    let king_orig = *board.get_sq_of( if side_to_move == Color::White {Piece::WKing} else {Piece::BKing} ).first().unwrap();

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
                 move_list[*index] = Move::make_move_castling(king_orig, Sq::F1);
                *index += 1;
            }
            if rights & (CastlingRights::WhiteOOO as u8) == 0b0010 { // white queenside
                 move_list[*index] = Move::make_move_castling(king_orig, Sq::C1);
                *index += 1;
            }
        }, 
        Color::Black => {
            if rights & (CastlingRights::BlackOO as u8) == 0b0100 { // black kingside
                 move_list[*index] = Move::make_move_castling(king_orig, Sq::F8);
                *index += 1;
            }
            if rights & (CastlingRights::BlackOOO as u8) == 0b1000 { // black queenside
                 move_list[*index] = Move::make_move_castling(king_orig, Sq::C8);
                *index += 1;
            }
        }
    }
}

pub(crate) fn generate_pawn_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
    let pawn_pos;
    let direction;
    let prom_rank;
    let two_move;
    match side_to_move {
        Color::White => {
            pawn_pos = board.get_sq_of(Piece::WPawn);
            direction = Direction::North;
            prom_rank = Rank::Rank8;
            two_move = Rank::Rank2;

        }
        Color::Black => {
            pawn_pos = board.get_sq_of(Piece::BPawn);
            direction = Direction::South;
            prom_rank = Rank::Rank1;
            two_move = Rank::Rank8;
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
                    piece_at_dest = board.at_sq(pawn_dest);
                    if board.at_sq(pawn_dest) == Piece::NoPiece {
                        move_list[*index] = Move::make_move(pawn_orig, pawn_dest);
                        *index += 1;
                    }
                }
            }
        }
    }

    let ep_sq = board.get_ep_sq();
    if ep_sq != Square::NONE { 
        if ep_sq.get_file() != File::AFile { // right capture for white / left for black
            pawn_dest = ep_sq.sub(direction).add(Direction::West); // pawn_dest acts as a origin here
            if board.at_sq(pawn_dest).piecetype() == PieceType::Pawn {
                move_list[*index] = Move::make_move_enpassant(pawn_dest, ep_sq);
                *index += 1;
            }
        } else if ep_sq.get_file() != File::HFile { //  left capture for white / right for black
            pawn_dest = ep_sq.sub(direction).add(Direction::East);  // pawn_dest acts as a origin here
            if board.at_sq(pawn_dest).piecetype() == PieceType::Pawn {
                move_list[*index] = Move::make_move_enpassant(pawn_dest, ep_sq);
                *index += 1;
            }
        }
    }
}

fn add_promotions(pawn_orig: Square, pawn_dest: Square, move_list: &mut [Move; 256], index: &mut usize) {
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Knight);
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Bishop);
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Rook);
    move_list[*index] = Move::make_move_promotion(pawn_orig, pawn_dest, PieceType::Queen);
    *index += 4;
}

const KNIGHT_MOVES: [&[Square]; 64] = [&[Sq::C2, Sq::B3], &[Sq::D2, Sq::C3, Sq::A3], &[Sq::E2, Sq::A2, Sq::D3, Sq::B3], &[Sq::F2, Sq::B2, Sq::E3, Sq::C3], &[Sq::G2, Sq::C2, Sq::F3, Sq::D3], &[Sq::H2, Sq::D2, Sq::G3, Sq::E3], &[Sq::E2, Sq::H3, Sq::F3], &[Sq::F2, Sq::G3], &[Sq::C3, Sq::C1, Sq::B4], &[Sq::D3, Sq::D1, Sq::C4, Sq::A4], &[Sq::E3, Sq::E1, Sq::A3, Sq::A1, Sq::D4, Sq::B4], &[Sq::F3, Sq::F1, Sq::B3, Sq::B1, Sq::E4, Sq::C4], &[Sq::G3, Sq::G1, Sq::C3, Sq::C1, Sq::F4, Sq::D4], &[Sq::H3, Sq::H1, Sq::D3, Sq::D1, Sq::G4, Sq::E4], &[Sq::E3, Sq::E1, Sq::H4, Sq::F4], &[Sq::F3, Sq::F1, Sq::G4], &[Sq::C4, Sq::C2, Sq::B5, Sq::B1], &[Sq::D4, Sq::D2, Sq::C5, Sq::A5, Sq::C1, Sq::A1], &[Sq::E4, Sq::E2, Sq::A4, Sq::A2, Sq::D5, Sq::B5, Sq::D1, Sq::B1], &[Sq::F4, Sq::F2, Sq::B4, Sq::B2, Sq::E5, Sq::C5, Sq::E1, Sq::C1], &[Sq::G4, Sq::G2, Sq::C4, Sq::C2, Sq::F5, Sq::D5, Sq::F1, Sq::D1], &[Sq::H4, Sq::H2, Sq::D4, Sq::D2, Sq::G5, Sq::E5, Sq::G1, Sq::E1], &[Sq::E4, Sq::E2, Sq::H5, Sq::F5, Sq::H1, Sq::F1], &[Sq::F4, Sq::F2, Sq::G5, Sq::G1], &[Sq::C5, Sq::C3, Sq::B6, Sq::B2], &[Sq::D5, Sq::D3, Sq::C6, Sq::A6, Sq::C2, Sq::A2], &[Sq::E5, Sq::E3, Sq::A5, Sq::A3, Sq::D6, Sq::B6, Sq::D2, Sq::B2], &[Sq::F5, Sq::F3, Sq::B5, Sq::B3, Sq::E6, Sq::C6, Sq::E2, Sq::C2], &[Sq::G5, Sq::G3, Sq::C5, Sq::C3, Sq::F6, Sq::D6, Sq::F2, Sq::D2], &[Sq::H5, Sq::H3, Sq::D5, Sq::D3, Sq::G6, Sq::E6, Sq::G2, Sq::E2], &[Sq::E5, Sq::E3, Sq::H6, Sq::F6, Sq::H2, Sq::F2], &[Sq::F5, Sq::F3, Sq::G6, Sq::G2], &[Sq::C6, Sq::C4, Sq::B7, Sq::B3], &[Sq::D6, Sq::D4, Sq::C7, Sq::A7, Sq::C3, Sq::A3], &[Sq::E6, Sq::E4, Sq::A6, Sq::A4, Sq::D7, Sq::B7, Sq::D3, Sq::B3], &[Sq::F6, Sq::F4, Sq::B6, Sq::B4, Sq::E7, Sq::C7, Sq::E3, Sq::C3], &[Sq::G6, Sq::G4, Sq::C6, Sq::C4, Sq::F7, Sq::D7, Sq::F3, Sq::D3], &[Sq::H6, Sq::H4, Sq::D6, Sq::D4, Sq::G7, Sq::E7, Sq::G3, Sq::E3], &[Sq::E6, Sq::E4, Sq::H7, Sq::F7, Sq::H3, Sq::F3], &[Sq::F6, Sq::F4, Sq::G7, Sq::G3], &[Sq::C7, Sq::C5, Sq::B8, Sq::B4], &[Sq::D7, Sq::D5, Sq::C8, Sq::A8, Sq::C4, Sq::A4], &[Sq::E7, Sq::E5, Sq::A7, Sq::A5, Sq::D8, Sq::B8, Sq::D4, Sq::B4], &[Sq::F7, Sq::F5, Sq::B7, Sq::B5, Sq::E8, Sq::C8, Sq::E4, Sq::C4], &[Sq::G7, Sq::G5, Sq::C7, Sq::C5, Sq::F8, Sq::D8, Sq::F4, Sq::D4], &[Sq::H7, Sq::H5, Sq::D7, Sq::D5, Sq::G8, Sq::E8, Sq::G4, Sq::E4], &[Sq::E7, Sq::E5, Sq::H8, Sq::F8, Sq::H4, Sq::F4], &[Sq::F7, Sq::F5, Sq::G8, Sq::G4], &[Sq::C8, Sq::C6, Sq::B5], &[Sq::D8, Sq::D6, Sq::C5, Sq::A5], &[Sq::E8, Sq::E6, Sq::A8, Sq::A6, Sq::D5, Sq::B5], &[Sq::F8, Sq::F6, Sq::B8, Sq::B6, Sq::E5, Sq::C5], &[Sq::G8, Sq::G6, Sq::C8, Sq::C6, Sq::F5, Sq::D5], &[Sq::H8, Sq::H6, Sq::D8, Sq::D6, Sq::G5, Sq::E5], &[Sq::E8, Sq::E6, Sq::H5, Sq::F5], &[Sq::F8, Sq::F6, Sq::G5], &[Sq::C7, Sq::B6], &[Sq::D7, Sq::C6, Sq::A6], &[Sq::E7, Sq::A7, Sq::D6, Sq::B6], &[Sq::F7, Sq::B7, Sq::E6, Sq::C6], &[Sq::G7, Sq::C7, Sq::F6, Sq::D6], &[Sq::H7, Sq::D7, Sq::G6, Sq::E6], &[Sq::E7, Sq::H6, Sq::F6], &[Sq::F7, Sq::G6]];

pub(crate) fn generate_knight_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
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

pub(crate) fn generate_rook_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
    const DIRECTIONS_I8: [i8; 4] = [Direction::North as i8, Direction::East as i8, Direction::South as i8, Direction::West as i8];
    let rook_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WRook} else {Piece::BRook});
    let mut curr_pos_i8;
    let mut dest_sq;
    for rook_orig in rook_pos {
        for direction in DIRECTIONS_I8 {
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
                }
            }
        }
    }
}

pub(crate) fn generate_bishop_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
    const DIRECTIONS_I8: [i8; 4] = [Direction::NorthEast as i8, Direction::SouthEast as i8, Direction::SouthWest as i8, Direction::NorthWest as i8];
    let bishop_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WBishop} else {Piece::BBishop});
    let mut curr_pos_i8;
    let mut dest_sq;
    for bishop_orig in bishop_pos {
        for direction in DIRECTIONS_I8 {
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
                }
            }
        }
    }
}

pub(crate) fn generate_queen_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
    const DIRECTIONS_I8: [i8; 8] = [Direction::North as i8, Direction::East as i8, Direction::South as i8, Direction::West as i8, Direction::NorthEast as i8, Direction::SouthEast as i8, Direction::SouthWest as i8, Direction::NorthWest as i8];
    let queen_pos = board.get_sq_of(if side_to_move == Color::White {Piece::WQueen} else {Piece::BQueen});
    let mut curr_pos_i8;
    let mut dest_sq;
    for queen_orig in queen_pos {
        for direction in DIRECTIONS_I8 {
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
                }
            }
        }
    }
}

pub(crate) fn generate_all_moves(board: &NormalBoard, side_to_move: Color, move_list: &mut [Move; 256], index: &mut usize) {
    generate_pawn_moves(board, side_to_move, move_list, index);
    generate_knight_moves(board, side_to_move, move_list, index);
    generate_bishop_moves(board, side_to_move, move_list, index);
    generate_rook_moves(board, side_to_move, move_list, index);
    generate_queen_moves(board, side_to_move, move_list, index);
    generate_king_moves(board, side_to_move, move_list, index);
}

fn move_dest_empty_or_capture(board: &NormalBoard, side_to_move: Color, piece_dest: Square) -> bool { // basically cannot capture own pieces. Maybe move to board
    let piece_at_dest = board.at_sq(piece_dest);
    (piece_at_dest == Piece::NoPiece) || (piece_at_dest.color() != side_to_move)
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_king_moves_center() {
        let a = NormalBoard::from_fen("8/6k1/8/8/8/8/1K6/8 w - - 0 1");
        let mut movelist: [Move; 256] = [MOVE_NONE; 256];
        let mut index: usize = 0;
        generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 8);
    }

    #[test]
    fn test_king_moves_edge() {
        let a = NormalBoard::from_fen("6k1/8/8/8/8/8/8/1K6 w - - 0 1");
        let mut movelist: [Move; 256] = [MOVE_NONE; 256];
        let mut index: usize = 0;
        generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 5);
    }

    #[test]
    fn test_king_moves_corner() {
        let a = NormalBoard::from_fen("7k/8/8/8/8/8/8/K7 w - - 0 1");
        let mut movelist: [Move; 256] = [MOVE_NONE; 256];
        let mut index: usize = 0;
        generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 3);
    }

    #[test]
    fn test_king_moves_castle() {
        let a = NormalBoard::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let mut movelist: [Move; 256] = [MOVE_NONE; 256];
        let mut index: usize = 0;
        generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 7);
    }

    #[test]
    fn test_en_passant() {
        let a = NormalBoard::from_fen("8/8/8/2pP4/8/8/8/K6k w - c6 0 2");
        let mut movelist: [Move; 256] = [MOVE_NONE; 256];
        let mut index: usize = 0;
        generate_pawn_moves(&a, a.side_to_move(), &mut movelist, &mut index);
        assert!(index == 2);
    }

    #[test]
    fn test_knight_moves() {
        
    }
}