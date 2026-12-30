use crate::gce::board::position::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;

pub(crate) static KNIGHT_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let offsets = [ (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (-1, 2), (1, -2), (-1, -2) ];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let orig_sq = Square::from_u8(sq_idx);
        let mut offset_idx = 0;
        while offset_idx < 8 {
            let dir= offsets[offset_idx];

            let n_file = dir.0 + orig_sq.get_file() as i8;
            let n_rank = dir.1 + orig_sq.get_rank() as i8;

            if 0 <= n_file && n_file < 8 && 0 <= n_rank && n_rank < 8  {
                bbs[sq_idx as usize].bitor_assign_c(BitBoard::from_sq(Square::from_i8(n_file + (n_rank << 3))));
            }
            offset_idx += 1;
        }
        sq_idx += 1;
    }
    bbs
};

pub(crate) static KING_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut i = 0;
    while i < 64 {
        let orig_sq = Square::from_u8(i);
        let mut x = -1;
        while x <= 1 {
            let mut y = -1;
            while y <= 1 {
                let n_file = x + orig_sq.get_file() as i8;
                let n_rank = y + orig_sq.get_rank() as i8;
                if 0 <= n_file && n_file < 8 && 0 <= n_rank && n_rank < 8  {
                    bbs[i as usize].bitor_assign_c(BitBoard::from_sq(Square::from_i8(n_file + (n_rank << 3))));
                }
                y += 1;
            }
            x += 1;
        }
        i += 1;
    }
    bbs
};

pub(crate) static FILE_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0x0101010101010101;

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {
            bbs[file + (rank << 3)] = BitBoard::new(initial << file);
            file += 1;
        }
        rank += 1;
    }

    bbs
};

pub(crate) static RANK_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0xff;

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {
            bbs[file + (rank << 3)] = BitBoard::new(initial << (rank << 3));
            file += 1;
        }
        rank += 1;
    }
    bbs
};

pub(crate) static MAIN_DIAGONAL_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0x8040201008040201u64; // diagonal from A1 to H8

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {

            let offset = (rank as i8) - (file as i8);

            if offset >= 0 {
                bbs[file + (rank << 3)] = BitBoard::new(initial << (offset << 3));
            } else {
                bbs[file + (rank << 3)] = BitBoard::new(initial >> (offset.abs() << 3));
            }

            file += 1;
        }
        rank += 1;
    }

    bbs
};

pub(crate) static COUNTER_DIAGONAL_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0x102040810204080u64; // diagonal from A8 to H1

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {

            let offset = (rank as i8) + (file as i8) - 7;

            if offset >= 0 {
                bbs[file + (rank << 3)] = BitBoard::new(initial << (offset << 3));
            } else {
                bbs[file + (rank << 3)] = BitBoard::new(initial >> (offset.abs() << 3));
            }

            file += 1;
        }
        rank += 1;
    }

    bbs
};

pub(crate) static ROOK_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut i = 0;
    while i < 64 {
        bbs[i] = FILE_MASKS[i].bitor_c(RANK_MASKS[i]);
        i += 1;
    }
    bbs
};

pub(crate) static BISHOP_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut i = 0;
    while i < 64 {
        bbs[i].bitor_assign_c(MAIN_DIAGONAL_MASKS[i]);
        bbs[i].bitor_assign_c(COUNTER_DIAGONAL_MASKS[i]);
        i += 1;
    }
    bbs
};

pub(crate) static QUEEN_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut i = 0;
    while i < 64 {
        bbs[i] = ROOK_MASKS[i].bitor_c(BISHOP_MASKS[i]);
        i += 1;
    }
    bbs
};

pub(crate) static RANK_ATTACKS: [[BitBoard; 64]; 8] = { // [file][blockers] // where blocker is 01111110 within a rank
    let mut bbs = [[BitBoard::ZERO; 64]; 8];

    let mut file = 0;
    while file < 8 {
        let mut blockers_idx = 0;
        while blockers_idx < 64 {
            let slider = BitBoard::ONE.shl_c(file);

            let blockers = BitBoard::new(((blockers_idx as u64) << 1));

            let attacks = (blockers.wrapping_sub(slider.shl_c(1)))
                                    .bitxor_c(
                                        blockers.reverse_bits()
                                            .wrapping_sub(slider.reverse_bits().shl_c(1))
                                            .reverse_bits()
                                    );
            bbs[file][blockers_idx] =  attacks.bitand_c(RANK_MASKS[0]);
            blockers_idx += 1;
        }
        file += 1;
    }

    bbs
};

pub struct MoveGenerator {
}

impl MoveGenerator {

    pub fn new() -> MoveGenerator {

        MoveGenerator{
        }
    }

    // generate all moves from from_sq to set bits in to_bb
    #[inline(always)]
    fn generate_moves(from_sq: Sq, mut to_bb: BitBoard, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        while to_bb != BitBoard::ZERO {
            let to_sq = to_bb.pop_lsb();
            move_list[*index] = Move::make_move(from_sq, to_sq);
            *index += 1;
        }
    }

    fn generate_king_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let king_sq = board.get_king_sq(side_to_move);
        let to_bb = KING_MASKS[king_sq.index()] & !board.get_color_pieces(side_to_move);
        MoveGenerator::generate_moves(king_sq, to_bb, move_list, index);
    }

    fn generate_castling_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        /*let rights = board.get_castling_rights().of_color(side_to_move);
        if rights.and(CastlingRights::KingSide) != CastlingRights::NoCastling {

        }
        if rights.and(CastlingRights::QueenSide) != CastlingRights::NoCastling {

        }*/
        let king_orig = board.get_king_sq(side_to_move);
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
        
        let direction;
        let prom_rank;
        let two_move;
        match side_to_move {
            Color::White => {
                direction = Direction::North;
                prom_rank = Rank::Rank7;
                two_move = Rank::Rank2;
            }
            Color::Black => {
                direction = Direction::South;
                prom_rank = Rank::Rank2;
                two_move = Rank::Rank7;
            }
        }

        let mut pawns = board.get_color_piecetype_pieces(PieceType::Pawn, side_to_move);

        let mut pawn_dest;
        let mut piece_at_dest;
        while pawns != BitBoard::ZERO {
            let pawn_orig = pawns.pop_lsb();
            if pawn_orig.get_rank() == prom_rank { // promotions
                pawn_dest = pawn_orig.add(direction);
                if board.at_sq(pawn_dest) as u16 == Piece::NoPiece as u16 { // move forward
                    MoveGenerator::add_promotions(pawn_orig, pawn_dest, move_list, index);
                }
                if pawn_orig.get_file() != File::HFile { // right capture for white / left for black
                    pawn_dest = pawn_orig.add(direction).add(Direction::East);
                    piece_at_dest = board.at_sq(pawn_dest);

                    if piece_at_dest != Piece::NoPiece && piece_at_dest.color() != side_to_move {
                        MoveGenerator::add_promotions(pawn_orig, pawn_dest, move_list, index);
                    }
                }
                if pawn_orig.get_file() != File::AFile { // left capture for white / right for black
                    pawn_dest = pawn_orig.add(direction).add(Direction::West);
                    piece_at_dest = board.at_sq(pawn_dest);

                    if piece_at_dest != Piece::NoPiece && piece_at_dest.color() != side_to_move {
                        MoveGenerator::add_promotions(pawn_orig, pawn_dest, move_list, index);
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

    fn generate_knight_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let mut knights = board.get_color_piecetype_pieces(PieceType::Knight, side_to_move);

        while knights != BitBoard::ZERO {
            let from_sq = knights.pop_lsb();
            let to_bb = KNIGHT_MASKS[from_sq.index()] & !board.get_color_pieces(side_to_move);
            MoveGenerator::generate_moves(from_sq, to_bb, move_list, index)
        }
    }

    #[inline(always)]
    fn hyperbola(&mut self, slider: BitBoard, mut blockers: BitBoard, relevant_sqs: BitBoard) -> BitBoard { // NOT allowed for rook rank attacks. blockers must include the slider itself. 
        blockers = blockers & relevant_sqs;

        // blockers ^ (blockers - 2(slider)) ^ blockers ^ (blockers.rev() - 2(slider.rev())).rev() = (blockers - 2(slider)) ^ (blockers.rev() - 2(slider.rev())).rev()
        let attacks = (blockers.wrapping_sub(slider << BitBoard::ONE)) ^ (blockers.swap_bytes().wrapping_sub(slider.swap_bytes() << BitBoard::ONE)).swap_bytes(); 

        attacks & relevant_sqs
    }

    #[inline(always)]
    fn generate_rook_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let mut rooks = board.get_color_piecetype_pieces(PieceType::Rook, side_to_move);
        let blockers = board.get_all_pieces();

        while rooks != BitBoard::ZERO {
            let from_sq_bb = rooks.pop_lsb_bb();
            let from_sq = from_sq_bb.lsb();
            let mut to_bb = BitBoard::ZERO;

            to_bb |= self.hyperbola(from_sq_bb, blockers, FILE_MASKS[from_sq.index()]);

            let shift = BitBoard::new((from_sq.to_u8() & 0b111000) as u64);
            let blockers6 = ((blockers >> shift) & BitBoard::new(0x7e)) >> BitBoard::ONE;
            to_bb |= RANK_ATTACKS[from_sq.get_file().index()][blockers6.get_bb() as usize] << shift;

            to_bb &= !board.get_color_pieces(side_to_move);
            MoveGenerator::generate_moves(from_sq, to_bb, move_list, index)
        }
    }

    #[inline(always)]
    fn generate_bishop_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let mut bishops = board.get_color_piecetype_pieces(PieceType::Bishop, side_to_move);
        let blockers = board.get_all_pieces();

        while bishops != BitBoard::ZERO {
            let from_sq_bb = bishops.pop_lsb_bb();
            let from_sq = from_sq_bb.lsb();
            let mut to_bb = BitBoard::ZERO;

            to_bb |= self.hyperbola(from_sq_bb, blockers, MAIN_DIAGONAL_MASKS[from_sq.index()]);
            to_bb |= self.hyperbola(from_sq_bb, blockers, COUNTER_DIAGONAL_MASKS[from_sq.index()]);

            to_bb &= !board.get_color_pieces(side_to_move);
            MoveGenerator::generate_moves(from_sq, to_bb, move_list, index)
        }
    }

    #[inline(always)]
    fn generate_queen_moves(&mut self, board: &Position, side_to_move: Color, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let mut queens = board.get_color_piecetype_pieces(PieceType::Queen, side_to_move);
        let blockers = board.get_all_pieces();

        while queens != BitBoard::ZERO {
            let from_sq_bb = queens.pop_lsb_bb();
            let from_sq = from_sq_bb.lsb();
            let mut to_bb = BitBoard::ZERO;

            to_bb |= self.hyperbola(from_sq_bb, blockers, FILE_MASKS[from_sq.index()]);
            to_bb |= self.hyperbola(from_sq_bb, blockers, MAIN_DIAGONAL_MASKS[from_sq.index()]);
            to_bb |= self.hyperbola(from_sq_bb, blockers, COUNTER_DIAGONAL_MASKS[from_sq.index()]);

            let shift = BitBoard::new((from_sq.to_u8() & 0b111000) as u64);
            let blockers6 = ((blockers >> shift) & BitBoard::new(0x7e)) >> BitBoard::ONE;
            to_bb |= RANK_ATTACKS[from_sq.get_file().index()][blockers6.get_bb() as usize] << shift;

            to_bb &= !board.get_color_pieces(side_to_move);
            MoveGenerator::generate_moves(from_sq, to_bb, move_list, index)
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
        self.generate_castling_moves(board, side_to_move, move_list, index);
    }

    pub fn generate_legal_moves(&mut self, board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize) {
        let start_index = *index;
        self.generate_all_moves(board, move_list, index);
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
            let king_sq = board.get_king_sq(board.side_to_move().flip());
            if !board.is_attacked(king_sq, board.side_to_move()) {
                move_list[write_index] = move_list[read_index];
                write_index += 1;
            }
            board.undo_move(undo_move_info);
        }
        *index = write_index;
    }

}

pub fn play_all_possible_to_depth(curr_depth: usize, max_depth: usize, counter: &mut u32, rec_counter: &mut u32, board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, data: &mut Vec<(String, u32)>, movegen: &mut MoveGenerator) {
    let start_index = *index;
    movegen.generate_legal_moves(board, move_list, index);
    let mut undo_info: UndoMoveInfo;
    for i in start_index..*index {
        if curr_depth == 0 {
            *rec_counter = 0;
        }
        //println!("Before do move: {}, we have: {}", move_list[i].to_string(), board.to_fen());
        let undo_info = board.do_move(move_list[i]);
        //println!("After do move: {}, we have: {}", move_list[i].to_string(), board.to_fen());
        if curr_depth < max_depth - 1 {
            play_all_possible_to_depth(curr_depth + 1, max_depth, counter, rec_counter, board, move_list, index, data, movegen);
        } else {
            *counter += 1;
            *rec_counter += 1;
        }
        if curr_depth == 0 {
            data.push((move_list[i].to_string(), *rec_counter));
        }
        //println!("Before undo move: {}, we have: {}", undo_info.get_cmove().to_string(), board.to_fen());
        board.undo_move(undo_info);
        //println!("Undid move: {}, resulting in: {}", undo_info.get_cmove().to_string(), board.to_fen());
    }
    *index = start_index;
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_knight() {
        let mut position = Position::from_fen("7k/8/2N5/8/8/8/5N2/7K w - - 0 1");
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;

        let mut movegen = MoveGenerator::new();

        movegen.generate_knight_moves(&mut position, Color::White, &mut move_list, &mut index);
        /*for i in 0..index {
            println!("Move {}: {}", i, move_list[i].to_string());
        }*/
        assert_eq!(index, 13);
    }

    #[test]
    fn test_rook() {
        let mut position = Position::from_fen("7k/3p4/8/3R4/8/8/3P4/7K w - - 0 1");
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;

        let mut movegen = MoveGenerator::new();

        movegen.generate_rook_moves(&mut position, Color::White, &mut move_list, &mut index);
        /*for i in 0..index {
            println!("Move {}: {}", i, move_list[i].to_string());
        }*/
        assert_eq!(index, 11);
    }

    #[test]
    fn test_bishop() {
        let mut position = Position::from_fen("7k/5p2/8/3B4/8/8/6P1/7K w - - 0 1");
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;

        let mut movegen = MoveGenerator::new();

        movegen.generate_bishop_moves(&mut position, Color::White, &mut move_list, &mut index);
        /*for i in 0..index {
            println!("Move {}: {}", i, move_list[i].to_string());
        }*/
        assert_eq!(index, 10);
    }

    #[test]
    fn perft_startpos_depth_6() {
        let mut a = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");

        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        let mut movegen = MoveGenerator::new();
        play_all_possible_to_depth(0, 6, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data, &mut movegen);

        assert_eq!(counter, 119060324);
    }

    #[test]
    fn perft_complicated_1_depth_5() {
        let mut a = Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");

        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        let mut movegen = MoveGenerator::new();
        play_all_possible_to_depth(0, 5, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data, &mut movegen);

        assert_eq!(counter, 193690690);
    }
    
    #[test]
    fn perft_endgame_1_depth_7() {
        let mut a = Position::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1");

        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        let mut movegen = MoveGenerator::new();
        play_all_possible_to_depth(0, 7, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data, &mut movegen);

        assert_eq!(counter, 178633661);
    }

    #[test]
    fn perft_endgame_2_depth_5() {
        let mut a = Position::from_fen("1k6/1b6/8/8/7R/8/8/4K2R b K - 0 1");

        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        let mut movegen = MoveGenerator::new();
        play_all_possible_to_depth(0, 5, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data, &mut movegen);

        data.sort();
        for i in data {
            println!("{}, {}", i.0, i.1);
        }

        assert_eq!(counter, 1063513);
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
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        let mut movegen = MoveGenerator::new();
        play_all_possible_to_depth(0, 4, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data, &mut movegen);
        /*println!("Total moves: {}", counter);
        data.sort();Ob
        for i in data {
            println!("{}, {}", i.0, i.1);
        }*/
        assert_eq!(counter, 4387586);  // max_depth = 4
        // assert_eq!(counter, 183872225); // max_depth = 5
    }

    #[test]
    fn test_complicated_depth_5() { // r3k2r/p1ppqpb1/bn2pnp1/3PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R b KQkq a3 0 1
        let mut a = Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R b KQkq a3 0 1");
        // a.do_move(Move::from_string("a1b1".to_string()));
        //a.do_move(Move::from_string("h3g2".to_string()));
        //a.do_move(Move::from_string("a2a3".to_string()));
        //println!("{}", a.to_fen());
        //a.do_move(Move::from_string("g2h1b".to_string()));
        //println!("{}", a.to_fen());
        let mut played_moves: Vec<UndoMoveInfo> = Vec::with_capacity(8);
        let mut movelist: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut counter = 0;
        let mut rec_counter = 0;
        let mut data = Vec::new();
        let mut movegen = MoveGenerator::new();
        play_all_possible_to_depth(0, 5, &mut counter, &mut rec_counter, &mut a, &mut movelist, &mut index, &mut data, &mut movegen);
        /*println!("Total moves: {}", counter);
        data.sort();Ob
        for i in data {
            println!("{}, {}", i.0, i.1);
        }*/
        // assert_eq!(counter, 4387586);  // max_depth = 4
        assert_eq!(counter, 183872225); // max_depth = 5
    }

    #[test]
    fn test_test() {
        let mut board = Position::from_fen("r3k2r/p1ppqpb1/1n2pnp1/3PN3/Pp2P3/1PN2Q1p/2PBbPPP/R3K2R b KQkq - 0 2");

        let mut played_moves: Vec<UndoMoveInfo> = Vec::with_capacity(8);
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        let mut movegen = MoveGenerator::new();

        movegen.generate_queen_moves(&mut board, Color::Black, &mut move_list, &mut index);

    }

}