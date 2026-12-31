use crate::gce::board::types::*;
use crate::gce::eval::eval_consts::*;
use crate::gce::board::position::*;
use crate::gce::moves::move_generator::*;
use crate::gce::moves::attacks::*;

pub const AFFECTED_FILE_PAWN_MASK: [BitBoard; 8] = {
    let mut bbs = [BitBoard::ZERO; 8];
    bbs[0] = FILE_MASKS[File::AFile.index()].bitor_c(FILE_MASKS[File::BFile.index()]);

    let mut file = 1;
    while file <= 6 {
        bbs[file].bitor_assign_c(FILE_MASKS[file - 1]);
        bbs[file].bitor_assign_c(FILE_MASKS[file]);
        bbs[file].bitor_assign_c(FILE_MASKS[file + 1]);
        file += 1;
    }
    bbs[7] = FILE_MASKS[File::GFile.index()].bitor_c(FILE_MASKS[File::HFile.index()]);

    bbs
};

pub const PASSED_PAWN_MASK: [[BitBoard; 64]; 2] = {
    let mut bbs = [[BitBoard::ZERO; 64]; 2];

    let mut file = 0;
    while file < 8 {
        let mut rank = 0;
        while rank < 8 {
            let sq_idx = file + (rank << 3);
            bbs[0][sq_idx] = AFFECTED_FILE_PAWN_MASK[file].unbounded_shl_c((rank + 1) << 3);
            bbs[1][sq_idx] = AFFECTED_FILE_PAWN_MASK[file].unbounded_shr_c((8 - rank) << 3);
            rank += 1;
        }
        file += 1;
    }

    bbs
};


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Evaluator {
    eval: i32,
    eval_pawn_structure: i32,
    eval_king_safety: i32,
    endgame_weight: i32, // note that this counts down, starting from 24
    endgame_eval: i32,
}

impl Evaluator {
    pub fn new() -> Evaluator {
        let eval = 0;
        let eval_pawn_structure = 0;
        let eval_king_safety = 0;
        
        let endgame_weight = 0;
        let endgame_eval = 0;

        Evaluator {
            eval,
            eval_pawn_structure,
            eval_king_safety,
            endgame_weight,
            endgame_eval
        }
    }

    pub fn init_add_piece(&mut self, board: &Board, piece: Piece, sq: Square) { // ONLY call when setting up position
        self.eval += PIECE_EVAL[piece.index()] + POSITIONAL_VALUES[piece.index()][sq.index()];
        self.endgame_weight += ENGAME_WEIGHTS[piece.index()];
        match piece.piecetype() {
            PieceType::Pawn => {
                self.endgame_eval += PAWN_ENDGAME_POS_VALUE[piece.color().index()][sq.index()];
            }
            PieceType::Bishop => {
                if board.get_piece_count(piece) == 2 {
                    self.eval += SIDED_BISHOP_PAIR_BONUS[piece.color().index()];
                }
            }
            PieceType::King => {
                self.endgame_eval += KING_ENDGAME_POS_VALUE[piece.color().index()][sq.index()];
            }
            _ => {}
        }
    }

    pub fn add_piece(&mut self, board: &Board, piece: Piece, sq: Square) {
        self.eval += PIECE_EVAL[piece.index()] + POSITIONAL_VALUES[piece.index()][sq.index()];
        self.endgame_weight += ENGAME_WEIGHTS[piece.index()];
        match piece.piecetype() {
            PieceType::Pawn => {
                self.endgame_eval += PAWN_ENDGAME_POS_VALUE[piece.color().index()][sq.index()];
                self.update_pawn_structure(board);
                self.update_king_safety(board);
            }
            PieceType::Bishop => {
                if board.get_piece_count(piece) == 2 {
                    self.eval += BISHOP_PAIR_BONUS
                }
            }
            _ => {}
        }
    }

    pub fn remove_piece(&mut self, board: &Board, piece: Piece, sq: Square) {
        self.eval -= PIECE_EVAL[piece.index()] + POSITIONAL_VALUES[piece.index()][sq.index()];
        self.endgame_weight -= ENGAME_WEIGHTS[piece.index()];
        match piece.piecetype() {
            PieceType::Pawn => {
                self.endgame_eval -= PAWN_ENDGAME_POS_VALUE[piece.color().index()][sq.index()];
                self.update_pawn_structure(board)
            }
            PieceType::Bishop => {
                if board.get_piece_count(piece) == 1 {
                    self.eval -= BISHOP_PAIR_BONUS
                }
            }
            _ => {}
        }
    }

    pub fn move_piece(&mut self, board: &Board, piece: Piece, from_sq: Square, to_sq: Square) {
        self.eval -= POSITIONAL_VALUES[piece.index()][from_sq.index()];
        self.eval += POSITIONAL_VALUES[piece.index()][to_sq.index()];
        if piece.piecetype() == PieceType::Pawn {
            self.endgame_eval -= PAWN_ENDGAME_POS_VALUE[piece.color().index()][from_sq.index()];
            self.endgame_eval += PAWN_ENDGAME_POS_VALUE[piece.color().index()][to_sq.index()];
            self.update_pawn_structure(board);
            self.update_king_safety(board);
        } else if piece.piecetype() == PieceType::King {
            self.endgame_eval -= KING_ENDGAME_POS_VALUE[piece.color().index()][from_sq.index()];
            self.endgame_eval += KING_ENDGAME_POS_VALUE[piece.color().index()][to_sq.index()];
            self.update_king_safety(board);
        }
    }

    pub fn add_castling(&mut self, rights: CastlingRights) {
        // note that these represent the change
        if rights.can_white_kingside_castle() {
            self.eval += 10;
        }
        if rights.can_white_queenside_castle() {
            self.eval += 10;
        }
        if rights.can_black_kingside_castle() {
            self.eval -= 10;
        }
        if rights.can_black_queenside_castle() {
            self.eval -= 10;
        }
    }

    pub fn remove_castling(&mut self, rights: CastlingRights) {
        // note that these represent the change
        if rights.can_white_kingside_castle() {
            self.eval -= 10;
        }
        if rights.can_white_queenside_castle() {
            self.eval -= 10;
        }
        if rights.can_black_kingside_castle() {
            self.eval += 10;
        }
        if rights.can_black_queenside_castle() {
            self.eval += 10;
        }
    }

    pub fn update_king_safety(&mut self, board: &Board) {
        self.eval -= self.eval_king_safety;
        self.eval_king_safety = 0;

        let pawns_around_white_king = (KING_MASKS[board.get_king_sq(Color::White).index()] & board.get_color_piecetype_pieces(PieceType::Pawn, Color::White)).count_ones() as i32;
        let pawns_around_black_king = (KING_MASKS[board.get_king_sq(Color::Black).index()] & board.get_color_piecetype_pieces(PieceType::Pawn, Color::Black)).count_ones() as i32;

        self.eval_king_safety = (pawns_around_white_king - pawns_around_black_king)*PAWN_AROUND_KING;
        self.eval += self.eval_king_safety
    }

    pub fn update_pawn_structure(&mut self, board: &Board) {
        self.eval -= self.eval_pawn_structure;
        self.eval_pawn_structure = 0;

        let mut white_pawns = board.get_color_piecetype_pieces(PieceType::Pawn, Color::White);
        let mut black_pawns = board.get_color_piecetype_pieces(PieceType::Pawn, Color::Black);


        while white_pawns != BitBoard::ZERO {
            let pawn = white_pawns.pop_lsb();

            if Evaluator::is_isolated_pawn(board, pawn, Color::White) { self.eval_pawn_structure += ISOLATED_PAWN_PENALITY }
            if Evaluator::is_passed_pawn(board, pawn, Color::White) { self.eval_pawn_structure += PASSED_PAWN_BONUS }
            if Evaluator::count_pawns_in_file_of_sq(pawn, white_pawns) >= 1 { self.eval_pawn_structure += DOUBLE_PAWN_PENALITY }
            
        }

        while black_pawns != BitBoard::ZERO {
            let pawn = black_pawns.pop_lsb();

            if Evaluator::is_isolated_pawn(board, pawn, Color::Black) { self.eval_pawn_structure -= ISOLATED_PAWN_PENALITY }
            if Evaluator::is_passed_pawn(board, pawn, Color::Black) { self.eval_pawn_structure -= PASSED_PAWN_BONUS }
            if Evaluator::count_pawns_in_file_of_sq(pawn, black_pawns) >= 1 { self.eval_pawn_structure -= DOUBLE_PAWN_PENALITY }
            
        }


        self.eval += self.eval_pawn_structure;
    }

    fn is_passed_pawn(board: &Board, sq: Square, color: Color) -> bool {
        PASSED_PAWN_MASK[color.index()][sq.index()] & board.get_color_piecetype_pieces(PieceType::Pawn, color.flip()) == BitBoard::ZERO
    }

    fn is_isolated_pawn(board: &Board, sq: Square, color: Color) -> bool {
        let file_index = sq.get_file().index();
        let adjacent_files_mask = AFFECTED_FILE_PAWN_MASK[file_index] & !FILE_MASKS[file_index];
        adjacent_files_mask & board.get_color_piecetype_pieces(PieceType::Pawn, color) == BitBoard::ZERO
    }

    fn count_pawns_in_file_of_sq(sq: Square, pawns: BitBoard) -> u32 {
        (FILE_MASKS[sq.get_file().index()] & pawns).count_ones()
    }

    pub fn get_eval(&self) -> i32 {
        self.eval + self.endgame_eval
    }
}