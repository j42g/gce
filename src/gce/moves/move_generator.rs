use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::moves::move_generation::*;
use crate::gce::board::types::Square as Sq;

pub struct MoveGenerator {
}

impl MoveGenerator {
    pub fn new() -> MoveGenerator {

        MoveGenerator{
        }
    }

    fn generate_king_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let king = if side_to_move == Color::White {Piece::WKing} else {Piece::BKing};
        let king_orig = board.get_king_sq(king);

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

    fn generate_pawn_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let pawn;
        let direction;
        let prom_rank;
        let two_move;
        match side_to_move {
            Color::White => {
                pawn = Piece::WPawn;
                direction = Direction::North;
                prom_rank = Rank::Rank7;
                two_move = Rank::Rank2;
            }
            Color::Black => {
                pawn = Piece::BPawn;
                direction = Direction::South;
                prom_rank = Rank::Rank2;
                two_move = Rank::Rank7;
            }
        }

        let mut pawn_dest;
        let mut piece_at_dest;
        for &pawn_orig in board.get_sq_of(pawn) {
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

    fn generate_knight_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let knight = if side_to_move == Color::White {Piece::WKnight} else {Piece::BKnight};
        for &knight_orig in board.get_sq_of(knight) {
            for knight_dest in KNIGHT_MOVES[knight_orig.index()] {
                if move_dest_empty_or_capture(board, side_to_move, *knight_dest) {
                    move_list[*index] = Move::make_move(knight_orig, *knight_dest);
                    *index += 1;
                }
            }
        }
    }

    fn generate_rook_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let rook = if side_to_move == Color::White {Piece::WRook} else {Piece::BRook};
        let mut curr_pos_i8;
        let mut dest_sq;
        for &rook_orig in board.get_sq_of(rook) {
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

    fn generate_bishop_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let bishop = if side_to_move == Color::White {Piece::WBishop} else {Piece::BBishop};
        let mut curr_pos_i8;
        let mut dest_sq;
        for &bishop_orig in board.get_sq_of(bishop) {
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

    fn generate_queen_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let queen = if side_to_move == Color::White {Piece::WQueen} else {Piece::BQueen};
        let mut curr_pos_i8;
        let mut dest_sq;
        for &queen_orig in board.get_sq_of(queen) {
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

    pub fn generate_all_moves(&mut self, board: &Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let side_to_move = board.side_to_move();
        self.generate_pawn_moves(board, side_to_move, move_list, index);
        self.generate_knight_moves(board, side_to_move, move_list, index);
        self.generate_bishop_moves(board, side_to_move, move_list, index);
        self.generate_rook_moves(board, side_to_move, move_list, index);
        self.generate_queen_moves(board, side_to_move, move_list, index);
        self.generate_king_moves(board, side_to_move, move_list, index);
    }

    pub fn generate_legal_moves(&mut self, board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        //let not_side_to_move = if side_to_move == Color::White {Color::Black} else {Color::White};
        let start_index = *index;
        self.generate_all_moves(board, move_list, index);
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
            let king_sq = board.get_king_sq(king);
            if !board.is_attacked(king_sq, board.side_to_move()) {
                move_list[write_index] = move_list[read_index];
                write_index += 1;
            }
            board.undo_move(undo_move_info);
        }
        *index = write_index;
    }
}