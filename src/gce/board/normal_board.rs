use std::cmp::min;

use crate::gce::board::types::*;
use crate::gce::eval::evaluator::*;
use crate::gce::moves::move_generation::*;

#[derive(Clone)]
pub(crate) struct Position {

    board: [Piece; 64],            // [sq] -> piece
    piece_sq: [[Square; 10]; 16],  // [piece][n] -> Square of n-th piece of type piece on board
    piece_count: [u8; 16],         // [piece as usize] -> count of that piece
    idx_of_sq: [u8; 64],           // [sq] -> index of board[sq] in piece_sq[piece][_]

    has_turn: Color,
    castling_rights: CastlingRights,
    en_passant: Square,
    fifty_move_rule: u8, // moves since pawn push or capture
    ply: u16,
    in_check: bool, // is side that has to move now in check

    hash: u64,
    ep_hashed: bool,
    position_history: Vec<u64>,

    eval: Eval
}

impl Position {

    pub fn new() -> Position {
        Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    }

    pub fn from_fen(fen: &str) -> Position {
        let split_fen: Vec<&str> = fen.split(" ").collect();
        let mut board: [Piece; 64] = [Piece::NoPiece; 64];
        let board_fen: Vec<&str> = split_fen.get(0).unwrap().split("/").collect();
        let mut sub_fen;
        let mut file: usize;
        let mut hash = 0;
        for (rank, i) in board_fen.iter().enumerate() {
            sub_fen = i.chars();
            file = 0;
            for sub_str in sub_fen {
                if "rnbqkpRNBQKP".contains(sub_str){
                    let sq = Square::from_u8((file + (7 - rank) * 8) as u8);
                    let piece = Piece::from_string(sub_str);
                    board[sq.index()] = piece;
                    hash ^= zobrist::add_piece(sq, piece);
                    file += 1;
                } else if "12345678".contains(sub_str) {
                    file += sub_str as usize - 48;
                }
            }
        }
        let mut piece_sq: [[Square; 10]; 16] = [[Square::NONE; 10]; 16];
        let mut piece_count: [u8; 16] = [0; 16];
        let mut idx_of_sq: [u8; 64] = [64; 64];
        for i in 0..64 {
            let piece = board[i];
            if piece != Piece::NoPiece {
                piece_sq[piece.index()][piece_count[piece.index()] as usize] = Square::from_u8(i as u8);
                idx_of_sq[i] = piece_count[piece.index()];
                piece_count[piece.index()] += 1;
            }
        }

        let has_turn = match *split_fen.get(1).unwrap() {
            "w" => Color::White,
            "b" => {hash ^= zobrist::side_to_move(); Color::Black},
            _ => panic!("Fehler im FEN!")
        };
        
        let castling_rights = CastlingRights::from_fen_string(split_fen.get(2).unwrap().to_string());
        hash ^= zobrist::castling(castling_rights);

        let mut hashed_ep_last_move = false;
        let en_passant = if *split_fen.get(3).unwrap() == "-" {
            Square::NONE
        } else {
            let en_passant_sq = Square::from_string(split_fen.get(3).unwrap().to_string());
            let mut should_hash_en_passant = false;
            if has_turn == Color::White {
                if en_passant_sq.get_file() != File::AFile {
                    if board[en_passant_sq.add(Direction::NorthWest).index()] == Piece::BPawn {
                        should_hash_en_passant = true;
                    } 
                }
                if !should_hash_en_passant && en_passant_sq.get_file() != File::HFile {
                    if board[en_passant_sq.add(Direction::NorthEast).index()] == Piece::BPawn {
                        should_hash_en_passant = true;
                    } 
                }
            } else {
                if en_passant_sq.get_file() != File::AFile {
                    if board[en_passant_sq.add(Direction::SouthWest).index()] == Piece::WPawn {
                        should_hash_en_passant = true;
                    } 
                }
                if !should_hash_en_passant && en_passant_sq.get_file() != File::HFile {
                    if board[en_passant_sq.add(Direction::SouthEast).index()] == Piece::WPawn {
                        should_hash_en_passant = true;
                    } 
                }
            }
            if should_hash_en_passant {
                hash ^= zobrist::en_passant(en_passant_sq.get_file());
            }
            hashed_ep_last_move = should_hash_en_passant;
            en_passant_sq
        };

        let fifty_move_rule = split_fen.get(4).unwrap().parse::<u8>().unwrap();
        let half_move_count = 2 * (split_fen.get(5).unwrap().parse::<u16>().unwrap() - 1) + if has_turn == Color::Black { 1 } else { 0 };
        let in_check = false;

        let position_history = Vec::new();

        let mut eval = Eval::new();
        for i in 0..64 {
            let piece = board[i as usize];
            let sq = Square::from_u8(i);
            if piece != Piece::NoPiece {
                eval.add_piece(piece, sq);
            }
        }
        eval.add_castling(castling_rights);

        let mut board = Position {
            board,
            has_turn,
            castling_rights: castling_rights,
            en_passant,
            fifty_move_rule,
            ply: half_move_count,
            in_check,
            piece_sq,
            piece_count,
            idx_of_sq,
            hash,
            ep_hashed: hashed_ep_last_move,
            position_history,
            eval
        };
        board.update_in_check();
        board


    }

    pub fn do_move(&mut self, cmove: Move) -> UndoMoveInfo { // must be a pseudo legal move
        let from_sq = cmove.from_sq();
        let to_sq = cmove.to_sq();
        let moved_piece = self.board[from_sq.index()];
        let captured_piece = self.board[to_sq.index()];
        let move_type = cmove.movetype();
        let undo_move_info = UndoMoveInfo::create(self.castling_rights, self.en_passant, cmove, captured_piece, self.fifty_move_rule, self.in_check, self.ep_hashed, self.eval);
        self.position_history.push(self.hash);

        if self.ep_hashed {
            self.hash ^= zobrist::en_passant(self.en_passant.get_file());
            self.ep_hashed = false;
        }
        self.en_passant = Square::NONE;

        match move_type {
            MoveType::Normal => {
                if captured_piece != Piece::NoPiece {
                    self.remove_piece(captured_piece, to_sq);
                }
                self.move_piece(moved_piece, from_sq, to_sq);
                // castling rights
                if self.castling_rights.any_castling() && (moved_piece.piecetype() == PieceType::King || self.board[to_sq.index()].piecetype() == PieceType::Rook || captured_piece.piecetype() == PieceType::Rook ) { // might have to remove castling rights
                    // king moved
                    if self.board[cmove.to_sq().index()].piecetype() == PieceType::King {
                        if self.has_turn == Color::White {
                            self.castling_rights = self.castling_rights.remove_white_castling();
                        } else {
                            self.castling_rights = self.castling_rights.remove_black_castling();
                        }
                    }
                    
                    // rook moved or captured
                    if to_sq == Square::H1 || from_sq == Square::H1  { 
                        self.castling_rights = self.castling_rights.remove_white_kingside_castling();
                    }
                    if to_sq== Square::A1 || from_sq == Square::A1  { 
                        self.castling_rights = self.castling_rights.remove_white_queenside_castling();
                    }
                    if to_sq == Square::H8 || from_sq == Square::H8  { 
                        self.castling_rights = self.castling_rights.remove_black_kingside_castling();
                    }
                    if to_sq == Square::A8 || from_sq == Square::A8  { 
                        self.castling_rights = self.castling_rights.remove_black_queenside_castling();
                    }
                }
                // en passant
                let mut should_hash_en_passant = false;
                if self.has_turn == Color::White {
                    if from_sq.get_rank() == Rank::Rank2 && to_sq.get_rank() == Rank::Rank4 && self.board[to_sq.index()].piecetype() == PieceType::Pawn { // pawn moved two squares
                        self.en_passant = from_sq.add(Direction::North);
                        if to_sq.get_file() != File::AFile {
                            if self.at_sq(to_sq.add(Direction::West)) == Piece::BPawn {
                                should_hash_en_passant = true;
                            } 
                        }
                        if !should_hash_en_passant && to_sq.get_file() != File::HFile {
                            if self.at_sq(to_sq.add(Direction::East)) == Piece::BPawn {
                                should_hash_en_passant = true;
                            } 
                        }
                    }
                } else {
                    if from_sq.get_rank() == Rank::Rank7 && to_sq.get_rank() == Rank::Rank5 && self.board[to_sq.index()].piecetype() == PieceType::Pawn { // pawn moved two squares
                        self.en_passant = cmove.from_sq().add(Direction::South);
                        if to_sq.get_file() != File::AFile {
                            if self.at_sq(to_sq.add(Direction::West)) == Piece::WPawn {
                                should_hash_en_passant = true;
                            } 
                        }
                        if !should_hash_en_passant && to_sq.get_file() != File::HFile {
                            if self.at_sq(to_sq.add(Direction::East)) == Piece::WPawn {
                                should_hash_en_passant = true;
                            } 
                        }
                    }
                }
                if should_hash_en_passant {
                    self.hash ^= zobrist::en_passant(self.en_passant.get_file());
                    self.ep_hashed = true;
                }
                // fifty move rile
                if captured_piece == Piece::NoPiece && self.board[to_sq.index()].piecetype() != PieceType::Pawn {
                    self.fifty_move_rule += 1;
                } else {
                    self.fifty_move_rule = 0;
                }
            },
            MoveType::Castling => {
                self.move_piece(moved_piece, from_sq, to_sq);
                match cmove {
                    Move::WHITE_KINGSIDE_CASTLE  => {
                        self.move_piece(Piece::WRook, Square::H1, Square::F1);
                        self.castling_rights = self.castling_rights.remove_white_castling();
                    }
                    Move::WHITE_QUEENSIDE_CASTLE => {
                        self.move_piece(Piece::WRook, Square::A1, Square::D1);
                        self.castling_rights = self.castling_rights.remove_white_castling();
                    }
                    Move::BLACK_KINGSIDE_CASTLE  => {
                        self.move_piece(Piece::BRook, Square::H8, Square::F8);
                        self.castling_rights = self.castling_rights.remove_black_castling();
                    }
                    Move::BLACK_QUEENSIDE_CASTLE => {
                        self.move_piece(Piece::BRook, Square::A8, Square::D8);
                        self.castling_rights = self.castling_rights.remove_black_castling();
                    }
                    _ => panic!("Somehow in Castling Move type, without move being on of the four castles")
                }
                self.fifty_move_rule += 1;
            },
            MoveType::Promotion => {
                if captured_piece != Piece::NoPiece {
                    self.remove_piece(captured_piece, to_sq);
                }
                self.remove_piece(moved_piece, from_sq);
                let promotion_piece = Piece::from_type_and_color(cmove.get_promotion_piece(), self.has_turn);
                self.add_piece(promotion_piece, to_sq);
                
                // castle rights
                if captured_piece.piecetype() == PieceType::Rook {
                    if to_sq == Square::H1  { 
                        self.castling_rights = self.castling_rights.remove_white_kingside_castling();
                    }
                    if to_sq == Square::A1  { 
                        self.castling_rights = self.castling_rights.remove_white_queenside_castling();
                    }
                    if to_sq == Square::H8 { 
                        self.castling_rights = self.castling_rights.remove_black_kingside_castling();
                    }
                    if to_sq == Square::A8  { 
                        self.castling_rights = self.castling_rights.remove_black_queenside_castling();
                    }
                }
                self.fifty_move_rule = 0;
            },
            MoveType::EnPassant => {
                let sq_of_capured_pawn = undo_move_info.get_ep_eq().add(if self.has_turn == Color::White {Direction::South} else {Direction::North});
                let captured_pawn = self.board[sq_of_capured_pawn.index()];
                self.remove_piece(captured_pawn, sq_of_capured_pawn);
                self.move_piece(moved_piece, from_sq, to_sq);
                self.fifty_move_rule = 0;
            }
        }
        // update some hash stuff
        self.hash ^= zobrist::side_to_move();

        let rights_changed = CastlingRights::from_u8(undo_move_info.get_castling_rights() as u8 ^ self.castling_rights as u8);
        if rights_changed != CastlingRights::NoCastling { // something changed
            self.hash ^= zobrist::castling(undo_move_info.get_castling_rights());
            self.hash ^= zobrist::castling(rights_changed);
            self.eval.remove_castling(rights_changed);
        }
        

        self.ply += 1;
        self.has_turn = if self.has_turn == Color::White {Color::Black} else {Color::White};
        self.update_in_check();
        undo_move_info
    }

    pub fn undo_move(&mut self, undo_move_info: UndoMoveInfo) {
        let captured_piece = undo_move_info.get_captured_piece();
        let cmove = undo_move_info.get_cmove();
        let from_sq = cmove.from_sq();
        let to_sq = cmove.to_sq();
        let moved_piece = self.board[to_sq.index()];

        self.en_passant = undo_move_info.get_ep_eq();
        self.castling_rights = undo_move_info.get_castling_rights();
        self.fifty_move_rule = undo_move_info.get_fifty_move_rule();
        self.in_check = undo_move_info.in_check();
        self.ep_hashed = undo_move_info.get_hashed_ep();
        

        match cmove.movetype() {
            MoveType::Normal => {
                self.move_piece(moved_piece, to_sq, from_sq);
                if captured_piece != Piece::NoPiece {
                    self.add_piece(captured_piece, to_sq);
                }
            },
            MoveType::Castling => {
                self.move_piece(moved_piece, to_sq, from_sq);
                match cmove {
                    Move::WHITE_KINGSIDE_CASTLE  => {
                        self.move_piece(Piece::WRook, Square::F1, Square::H1);
                    }
                    Move::WHITE_QUEENSIDE_CASTLE => {
                        self.move_piece(Piece::WRook, Square::D1, Square::A1);
                    }
                    Move::BLACK_KINGSIDE_CASTLE  => {
                        self.move_piece(Piece::BRook, Square::F8, Square::H8);
                    }
                    Move::BLACK_QUEENSIDE_CASTLE => {
                        self.move_piece(Piece::BRook, Square::D8, Square::A8);
                    }
                    _ => panic!("Somehow in Castling Move type, without move being on of the four castles")
                }
            },
            MoveType::EnPassant => {
                self.move_piece(moved_piece, to_sq, from_sq);
                if self.has_turn == Color::Black { // white moved
                    self.add_piece(Piece::BPawn, self.en_passant.add(Direction::South));
                } else { // black moved
                    self.add_piece(Piece::WPawn, self.en_passant.add(Direction::North));
                }
            },
            MoveType::Promotion => {
                self.remove_piece(moved_piece, to_sq);
                self.add_piece(if self.has_turn == Color::Black {Piece::WPawn} else {Piece::BPawn}, from_sq);
                if captured_piece != Piece::NoPiece {
                    self.add_piece(captured_piece, to_sq);
                }
            },
        }
        self.hash = self.position_history.pop().unwrap();
        self.eval = undo_move_info.get_eval();
        self.ply -= 1;
        self.has_turn = if self.has_turn == Color::White {Color::Black} else {Color::White};
    }

    pub fn is_attacked(&self, square: Square, attacking_side: Color) -> bool {
        let pawn_left;
        let pawn_right;
        let king;
        let queen;
        let rook;
        let bishop;
        let knight;
        let pawn;
        let impossible_pawn_rank;
        match attacking_side {
            Color::White => {
                pawn_left = Direction::SouthWest;
                pawn_right = Direction::SouthEast;
                king = Piece::WKing;
                queen = Piece::WQueen;
                rook = Piece::WRook;
                bishop = Piece::WBishop;
                knight = Piece::WKnight;
                pawn = Piece::WPawn;
                impossible_pawn_rank = Rank::Rank1;
            },
            Color::Black => {
                pawn_left = Direction::NorthWest;
                pawn_right = Direction::NorthEast;
                king = Piece::BKing;
                queen = Piece::BQueen;
                rook = Piece::BRook;
                bishop = Piece::BBishop;
                knight = Piece::BKnight;
                pawn = Piece::BPawn;
                impossible_pawn_rank = Rank::Rank8;
            }
        }
        // kings
        for pos_sq in KING_MOVES[square.index()] {
            if self.board[pos_sq.index()] == king { return true }
        }

        // knights
        for pos_sq in KNIGHT_MOVES[square.index()] {
            if self.board[pos_sq.index()] == knight { return true }
        }

        // pawns
        if square.get_rank() != impossible_pawn_rank {
            if square.get_file() != File::AFile {
                if self.board[square.add(pawn_left).index()] == pawn { return true }
            }
            if square.get_file() != File::HFile {
                if self.board[square.add(pawn_right).index()] == pawn { return true }
            }
        }

        // straights
        const DIRECTIONS_S_I8: [i8; 4] = [Direction::North as i8, Direction::East as i8, Direction::South as i8, Direction::West as i8];
        let mut curr_pos_i8;
        for direction in DIRECTIONS_S_I8 {
            curr_pos_i8 = square.to_i8();
            loop {
                if (direction == Direction::North as i8 && curr_pos_i8 > 55)  // edge of board testing
                    || (direction == Direction::East as i8 && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                    || (direction == Direction::South as i8 && curr_pos_i8 < 8)
                    || (direction == Direction::West as i8 && curr_pos_i8 & 0x7 == 0) {
                    break;
                } 
                curr_pos_i8 += direction;
                if self.board[curr_pos_i8 as usize] == rook || self.board[curr_pos_i8 as usize] == queen { return true }
                else if self.board[curr_pos_i8 as usize] != Piece::NoPiece { break }
            }
        }

        // diagonals
        const DIRECTIONS_D_I8: [i8; 4] = [Direction::NorthEast as i8, Direction::SouthEast as i8, Direction::SouthWest as i8, Direction::NorthWest as i8];
        let mut curr_pos_i8;
        for direction in DIRECTIONS_D_I8 {
            curr_pos_i8 = square.to_i8();
            loop {
                if ((direction == Direction::NorthEast as i8  || direction == Direction::NorthWest as i8) && curr_pos_i8 > 55)  // edge of board testing
                    || ((direction == Direction::NorthEast as i8  || direction == Direction::SouthEast as i8) && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                    || ((direction == Direction::SouthEast as i8  || direction == Direction::SouthWest as i8) && curr_pos_i8 < 8)
                    || ((direction == Direction::NorthWest as i8  || direction == Direction::SouthWest as i8) && curr_pos_i8 & 0x7 == 0) {
                    break;
                } 
                curr_pos_i8 += direction;
                if self.board[curr_pos_i8 as usize] == bishop || self.board[curr_pos_i8 as usize] == queen { return true }
                else if self.board[curr_pos_i8 as usize] != Piece::NoPiece { break }
            }
        }
        false
    }

    fn update_in_check(&mut self) { // checks whether color with has_turn is in check
        self.in_check = if self.has_turn == Color::White {
            let king_sq = self.piece_sq[Piece::WKing as usize][0];
            self.is_attacked(king_sq, Color::Black)
        } else {
            let king_sq = self.piece_sq[Piece::BKing as usize][0];
            self.is_attacked(king_sq, Color::White)
        }
    }

    fn add_piece(&mut self, piece: Piece, sq: Square) {
        self.board[sq.index()] = piece;
        self.piece_sq[piece.index()][self.piece_count[piece.index()] as usize] = sq;
        self.idx_of_sq[sq.index()] = self.piece_count[piece.index()];
        self.piece_count[piece.index()] += 1;
        self.hash ^= zobrist::add_piece(sq, piece);
        self.eval.add_piece(piece, sq);
        // bishop pair
        if piece == Piece::WBishop {
            if self.piece_count[piece.index()] == 2 {
                self.eval.update_bishop_pair(Color::White, true);
            }
        } else if piece == Piece::BBishop {
            if self.piece_count[piece.index()] == 2 {
                self.eval.update_bishop_pair(Color::Black, true);
            }
        }
    }

    fn remove_piece(&mut self, piece: Piece, sq: Square) {
        self.board[sq.index()] = Piece::NoPiece;
        self.piece_count[piece.index()] -= 1;
        let sq_of_piecetype_last_piece = self.piece_sq[piece.index()][self.piece_count[piece.index()] as usize];
        let index_in_piecetable_of_piecetype_last_piece = self.idx_of_sq[sq.index()];
        self.piece_sq[piece.index()][index_in_piecetable_of_piecetype_last_piece as usize] = sq_of_piecetype_last_piece;
        self.idx_of_sq[sq_of_piecetype_last_piece.index()] = index_in_piecetable_of_piecetype_last_piece;
        self.hash ^= zobrist::remove_piece(sq, piece);
        self.eval.remove_piece(piece, sq);
        // bishop pair
        if piece == Piece::WBishop {
            if self.piece_count[piece.index()] == 1 {
                self.eval.update_bishop_pair(Color::White, false);
            }
        } else if piece == Piece::BBishop {
            if self.piece_count[piece.index()] == 1 {
                self.eval.update_bishop_pair(Color::Black, false);
            }
        }
    }

    fn move_piece(&mut self, piece: Piece, from_sq: Square, to_sq: Square) {
        self.board[to_sq.index()] = piece;
        self.board[from_sq.index()] = Piece::NoPiece;
        let index_in_piecetable = self.idx_of_sq[from_sq.index()];
        self.piece_sq[piece.index()][index_in_piecetable as usize] = to_sq;
        self.idx_of_sq[to_sq.index()] = index_in_piecetable;
        self.hash ^= zobrist::move_piece(from_sq, to_sq, piece);
        self.eval.move_piece(piece, from_sq, to_sq);
    }
    
    pub fn is_draw(&self) -> bool { // use only for search
        if self.fifty_move_rule >= 100 {
            return true;
        }
        let len = self.position_history.len();
        let max_back = min(len, self.fifty_move_rule as usize);
        let mut i = 2;
        while i <= max_back {
            if self.hash == self.position_history[len - i] {
                return true;
            }

            i += 2;
        }
        false
    }

    pub fn get_sq_of(&self, piece: Piece) -> &[Square] {
        let piece_index = piece.index();
        let count = self.piece_count[piece_index] as usize;
        &self.piece_sq[piece_index][..count]
    }

    pub fn get_king_sq(&self, king: Piece) -> Square {
        self.piece_sq[king.index()][0]
    }

    pub fn get_piece_count(&self, piece: Piece) -> u8 {
        self.piece_count[piece.index()]
    }
    
    pub fn in_check(&self) -> bool {
        self.in_check
    }

    pub fn side_to_move(&self) -> Color {
        self.has_turn
    }

    pub fn get_ply(&self) -> u16 {
        self.ply
    }

    pub fn get_fifty_move_rule(&self) -> u8 {
        self.fifty_move_rule
    }

    pub fn get_ep_sq(&self) -> Square {
        self.en_passant
    }

    pub fn get_castling_rights(&self) -> CastlingRights {
        self.castling_rights
    }

    pub fn set_to_at_index(&mut self, file: usize, rank: usize, piece: Piece) {
        self.board[file + rank * 8] = piece;
    }

    pub fn set_to_at_file_and_rank(&mut self, file: File, rank: Rank, piece: Piece) {
        self.board[file as usize + (rank as usize * 8)] = piece;
    }

    pub fn at_sq(&self, sq: Square) -> Piece {
        self.board[sq.index()]
    }

    pub fn at(&mut self, file: File, rank: Rank) -> Piece {
        self.board[file as usize + (rank as usize * 8)]
    }

    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for rank in (0..8).rev() {
            for file in 0..8 {
                s += self.board[file + rank * 8].to_string();
            }
            s += "\n";
        }
        s
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        // board
        let mut empty_counter: u8;
        for rank in (0..8 as usize).rev() {
            empty_counter = 0;
            for file in 0..8 as usize {
                if self.board[rank * 8 + file] == Piece::NoPiece {
                    empty_counter += 1
                } else {
                    if empty_counter != 0 {
                        fen += &empty_counter.to_string();
                    }
                    fen += self.board[rank * 8 + file].to_string();
                    empty_counter = 0;
                }
            }
            if empty_counter != 0 {
                fen += &empty_counter.to_string();
            }
            if rank != 0 {
                fen += "/";
            }
        }

        // side to move
        fen += if self.has_turn == Color::White { " w " } else { " b " };
        // castling rights
        fen += &CastlingRights::to_fen(self.castling_rights);
        // en passant
        if self.en_passant == Square::NONE {
            fen += " -"
        } else {
            fen += " ";
            fen += &Square::to_string(self.en_passant);
        };
        // fifty move rule
        fen += " ";
        fen += &self.fifty_move_rule.to_string();
        // move count
        fen += " ";
        fen += &(self.ply / 2 + 1).to_string();
        fen
    }

    pub fn get_hash(&self) -> u64 {
        self.hash
    }

    pub fn get_eval(&self) -> i32 {
        self.eval.get_eval()
    }

    pub fn get_sided_eval(&self) -> i32 {
        if self.has_turn == Color::White {
            self.eval.get_eval()
        } else {
            -self.eval.get_eval()
        }
    }
}
