
use crate::gce::board::types::*;
use crate::gce::eval::simple_eval::*;
use crate::gce::moves::move_generation::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eval {
    eval: i32,
    eval_pawn_structure: i32,
    eval_king_safety: i32,

    pawn_mask: [[u8; 8]; 2],
    /* These masks work in the following way. The first index indicates the color and the second index gives the file and the bit is rank.
       So pawn_mask[0][1] = 0b0000010 means there is a white pawn on b2.*/
    king_sqs: [Square; 2],
}

impl Eval {
    pub fn new() -> Eval {
        let eval = 0;
        let eval_pawn_structure = 0;
        let eval_king_safety = 0;

        let pawn_mask = [[0; 8]; 2];
        let king_sqs = [Square::NONE; 2];



        Eval {
            eval,
            eval_pawn_structure,
            eval_king_safety,
            pawn_mask,
            king_sqs
        }
    }

    pub fn add_piece(&mut self, piece: Piece, sq: Square) {
        self.eval += PIECE_EVAL[piece.index()] + POSITIONAL_VALUES[piece.index()][sq.index()];
        if piece.piecetype() == PieceType::Pawn {
            self.pawn_mask[piece.color().index()][sq.get_file().index()] ^= 1 << sq.get_rank().index();
            self.update_pawn_structure();
            if self.king_sqs[Color::White.index()] != Square::NONE &&  self.king_sqs[Color::Black.index()] != Square::NONE {
                self.update_king_safety();
            }
        } else if piece.piecetype() == PieceType::King {
            self.king_sqs[piece.color().index()] = sq;
            if self.king_sqs[Color::White.index()] != Square::NONE &&  self.king_sqs[Color::Black.index()] != Square::NONE {
                self.update_king_safety();
            }
        }
    }

    pub fn remove_piece(&mut self, piece: Piece, sq: Square) {
        self.eval -= PIECE_EVAL[piece.index()] + POSITIONAL_VALUES[piece.index()][sq.index()];
        if piece.piecetype() == PieceType::Pawn {
            self.pawn_mask[piece.color().index()][sq.get_file().index()] ^= 1 << sq.get_rank().index();
            self.update_pawn_structure();
            self.update_king_safety();
        }
    }

    pub fn move_piece(&mut self, piece: Piece, from_sq: Square, to_sq: Square) {
        self.eval -= POSITIONAL_VALUES[piece.index()][from_sq.index()];
        self.eval += POSITIONAL_VALUES[piece.index()][to_sq.index()];
        if piece.piecetype() == PieceType::Pawn {
            self.pawn_mask[piece.color().index()][from_sq.get_file().index()] ^= 1 << from_sq.get_rank().index();
            self.pawn_mask[piece.color().index()][to_sq.get_file().index()] ^= 1 << to_sq.get_rank().index();
            self.update_pawn_structure();
            self.update_king_safety();
        } else if piece.piecetype() == PieceType::King {
            self.king_sqs[piece.color().index()] = to_sq;
            self.update_king_safety();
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

    pub fn update_bishop_pair(&mut self, side: Color, add: bool) {
        if (side == Color::White && add) || (side == Color::Black && !add) {
            self.eval += BISHOP_PAIR_BONUS;
        } else {
            self.eval -= BISHOP_PAIR_BONUS;
        }
    }

    pub fn update_king_safety(&mut self) {
        self.eval -= self.eval_king_safety;
        self.eval_king_safety = 0;

        let white_king_sq = self.king_sqs[Color::White.index()];
        let black_king_sq = self.king_sqs[Color::Black.index()];
        if !(white_king_sq.to_u8() <= 63) {
            println!("PROBLEM")
        }
        if !(black_king_sq.to_u8() <= 63) {
            println!("PROBLEM")
        }

        if white_king_sq.get_rank() != Rank::Rank8 {

            if self.is_pawn_at(Color::White, white_king_sq.add(Direction::North).get_file_rank()) {
                self.eval_king_safety += PAWN_INFRONT_OF_KING;
            }
            if white_king_sq.get_file() != File::AFile {
                if self.is_pawn_at(Color::White, white_king_sq.add(Direction::NorthWest).get_file_rank()) {
                    self.eval_king_safety += PAWN_INFRONT_OF_KING;
                }
            }
            if white_king_sq.get_file() != File::HFile {
                if self.is_pawn_at(Color::White, white_king_sq.add(Direction::NorthEast).get_file_rank()) {
                    self.eval_king_safety += PAWN_INFRONT_OF_KING;
                }
            }
        }
        
        if black_king_sq.get_rank() != Rank::Rank1 {
            if self.is_pawn_at(Color::Black, black_king_sq.add(Direction::South).get_file_rank()) {
                self.eval_king_safety += PAWN_INFRONT_OF_KING;
            }
            if black_king_sq.get_file() != File::AFile {
                if self.is_pawn_at(Color::Black, black_king_sq.add(Direction::SouthWest).get_file_rank()){
                    self.eval_king_safety -= PAWN_INFRONT_OF_KING;
                }
            }
            if black_king_sq.get_file() != File::HFile {
                if self.is_pawn_at(Color::Black, black_king_sq.add(Direction::SouthEast).get_file_rank()) {
                    self.eval_king_safety -= PAWN_INFRONT_OF_KING;
                }
            }
        }
        self.eval += self.eval_king_safety
    }

    fn is_pawn_at(self, color: Color, (file, rank): (File, Rank)) -> bool {
        (self.pawn_mask[color.index()][file.index()] >> rank.index()) & 1 != 0
    }

    pub fn update_pawn_structure(&mut self) {
        self.eval -= self.eval_pawn_structure;
        self.eval_pawn_structure = 0;

        for file in 0..8 {
            let white_curr_file_mask = self.pawn_mask[Color::White.index()][file];
            let black_curr_file_mask = self.pawn_mask[Color::Black.index()][file];
            let white_pawn_count_in_file = white_curr_file_mask.count_ones();
            let black_pawn_count_in_file = black_curr_file_mask.count_ones();
            // double/tripled pawns
            if white_pawn_count_in_file == 2 {
                self.eval_pawn_structure += DOUBLE_PAWN_PENALITY;
            } else if white_pawn_count_in_file == 3 {
                self.eval_pawn_structure += TRIPLED_PAWN_PENALITY;
            } else if white_pawn_count_in_file > 3 {
                self.eval_pawn_structure += TRIPLED_PAWN_PENALITY + TRIPLED_PAWN_PENALITY;
            }

            if black_pawn_count_in_file == 2 {
                self.eval_pawn_structure -= DOUBLE_PAWN_PENALITY;
            } else if black_pawn_count_in_file == 3 {
                self.eval_pawn_structure -= TRIPLED_PAWN_PENALITY;
            } else if black_pawn_count_in_file > 3 {
                self.eval_pawn_structure -= TRIPLED_PAWN_PENALITY + TRIPLED_PAWN_PENALITY;
            }
            
            if white_pawn_count_in_file != 0 {
                if self.is_isolated_file(Color::White, file) {
                    self.eval_pawn_structure += ISOLATED_PAWN_PENALITY;
                }
                if self.is_white_passed_pawn(file, white_curr_file_mask.bit_width() as usize - 1) {
                    self.eval_pawn_structure += PASSED_PAWN_BONUS;
                }
            }

            if black_pawn_count_in_file != 0 {
                if self.is_isolated_file(Color::Black, file) {
                    self.eval_pawn_structure -= ISOLATED_PAWN_PENALITY;
                }
                if self.is_black_passed_pawn(file, 8 - black_curr_file_mask.trailing_zeros() as usize) {
                    self.eval_pawn_structure -= PASSED_PAWN_BONUS;
                }
            }
        }
        self.eval += self.eval_pawn_structure;
    }

    fn is_isolated_file(&self, side: Color, file: usize) -> bool {
        let mut friends = 0;
        if file != 0 {
            friends |= self.pawn_mask[side.index()][file - 1];
        }
        if file != 7 {
            friends |= self.pawn_mask[side.index()][file + 1];
        }
        return friends == 0;
    }

    fn is_white_passed_pawn(&self, file: usize, rank: usize) -> bool { // there is a white pawn on (file, rank)
        let mut enemies = self.pawn_mask[Color::Black.index()][file];
        if file != 0 {
            enemies |= self.pawn_mask[Color::Black.index()][file - 1];
        }
        if file != 7 {
            enemies |= self.pawn_mask[Color::Black.index()][file + 1];
        }
        return (enemies >> (rank + 1)) == 0

    }

    fn is_black_passed_pawn(&self, file: usize, rank: usize) -> bool { // there is a black pawn on (file, rank)
        let mut enemies = self.pawn_mask[Color::White.index()][file];
        if file != 0 {
            enemies |= self.pawn_mask[Color::White.index()][file - 1];
        }
        if file != 7 {
            enemies |= self.pawn_mask[Color::White.index()][file + 1];
        }
        return (enemies & ((1 << rank) - 1)) == 0;
    }

    pub fn get_eval(&self) -> i32 {
        self.eval
    }
}