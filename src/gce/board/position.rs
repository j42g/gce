use std::cmp::min;

use crate::gce::board::types::*;
use crate::gce::eval::evaluator::*;
use crate::gce::moves::attacks::{BISHOP_ATTACK_MASKS, KING_MASKS, KNIGHT_MASKS, ROOK_ATTACK_MASKS};


#[derive(Clone)]
pub(crate) struct Board {
    bb_piecetype: [BitBoard; 7], // [piectype] -> bitboard of all pieces of that type (regardless of color)
    bb_color: [BitBoard; 2], // [color] ->  all piece of that color
    board: [Piece; 64], // [square] -> piece on that square
    piece_count: [u8; 16], // [piece] -> number of that piece
}

impl Board {
    pub fn new() -> Board {
        let bb_piecetype = [BitBoard::new(0); 7];
        let bb_color = [BitBoard::new(0); 2];
        let board = [Piece::NoPiece; 64];
        let piece_count = [0; 16];

        Board { bb_piecetype, bb_color, board, piece_count }
    }

    #[inline(always)]
    pub fn get_all_pieces(&self) -> BitBoard {
        self.bb_color[Color::White.index()] | self.bb_color[Color::Black.index()]
    }
    
    #[inline(always)]
    pub fn get_color_pieces(&self, color: Color) -> BitBoard {
        self.bb_color[color.index()]
    }
    
    #[inline(always)]
    pub fn get_piecetype_pieces(&self, piecetype: PieceType) -> BitBoard {
        self.bb_color[piecetype.index()]
    }

    #[inline(always)]
    pub fn get_color_piecetype_pieces(&self, piecetype: PieceType, color: Color) -> BitBoard {
        self.bb_piecetype[piecetype.index()] & self.bb_color[color.index()]
    }

    #[inline(always)]
    pub fn get_king_sq(&self, color: Color) -> Square {
        self.get_color_piecetype_pieces(PieceType::King, color).lsb()
    }

    #[inline(always)]
    pub fn get_piece_count(&self, piece: Piece) -> u8 {
        self.piece_count[piece.index()]
    }

    #[inline(always)]
    pub fn at_sq(&self, sq: Square) -> Piece {
        self.board[sq.index()]
    }
}

#[derive(Clone)]
pub(crate) struct Position {
    board: Board, // represents information regarding the pieces on the board

    has_turn: Color,
    castling_rights: CastlingRights,
    en_passant: Square,
    fifty_move_rule: u8, // moves since pawn push or capture
    ply: u16,
    in_check: bool, // is side that has to move now in check

    hash: u64,
    ep_hashed: bool,
    position_history: Vec<u64>, // contains the hashes of the previous positions.

    eval: Evaluator
}

impl Position {

    pub fn new() -> Position {
        Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    }

    pub fn from_fen(fen: &str) -> Position {
        let board = Board::new();

        let has_turn = Color::White;
        let castling_rights = CastlingRights::NoCastling;
        let en_passant = Square::NONE;
        let fifty_move_rule = 0;
        let ply = 0;
        let in_check = false;
        let hash = 0;
        let ep_hashed = false;
        let position_history = Vec::new();
        let eval = Evaluator::new();

        let mut position = Position {
            board,
            has_turn,
            castling_rights,
            en_passant,
            fifty_move_rule,
            ply,
            in_check,
            hash,
            ep_hashed,
            position_history,
            eval,
        };

        let split_fen: Vec<&str> = fen.split(" ").collect();

        let board_fen: Vec<&str> = split_fen.get(0).unwrap().split("/").collect();
        let mut sub_fen;
        let mut file: usize;

        for (rank, i) in board_fen.iter().enumerate() {
            sub_fen = i.chars();
            file = 0;
            for sub_str in sub_fen {
                if "rnbqkpRNBQKP".contains(sub_str){
                    let sq = Square::from_u8((file + (7 - rank) * 8) as u8);
                    let piece = Piece::from_string(sub_str);
                    position.init_add_piece(piece, sq);
                    file += 1;
                } else if "12345678".contains(sub_str) {
                    file += sub_str as usize - 48;
                }
            }
        }

        let has_turn = match *split_fen.get(1).unwrap() {
            "w" => Color::White,
            "b" => {position.hash ^= zobrist::side_to_move(); Color::Black},
            _ => panic!("Fehler im FEN!")
        };
        position.has_turn = has_turn;
        
        let castling_rights = CastlingRights::from_fen_string(split_fen.get(2).unwrap().to_string());
        position.castling_rights = castling_rights;
        position.eval.add_castling(castling_rights);
        position.hash ^= zobrist::castling(castling_rights);

        /*  Check whether there is an en passant square AND if there is can it be captured. This is important for zobrist hasing, we only wanna hash
            en passant, if the capture is possible. Because we use this for TT. Assume the same position happens twice, but once with an EP square.
            If it is non capturable, the same moves are possible, so we do wanna use the stored eval. Also used for threefold repitition.
            TODO: One should also check whether the capture is a legal move.
         */
        let mut hashed_ep_last_move = false;
        let en_passant = if *split_fen.get(3).unwrap() == "-" { 
            Square::NONE
        } else {
            let en_passant_sq = Square::from_string(split_fen.get(3).unwrap().to_string());
            let mut should_hash_en_passant = false;
            if has_turn == Color::White {
                if en_passant_sq.get_file() != File::AFile {
                    if position.board.board[en_passant_sq.add(Direction::NorthWest).index()] == Piece::BPawn {
                        should_hash_en_passant = true;
                    } 
                }
                if !should_hash_en_passant && en_passant_sq.get_file() != File::HFile {
                    if position.board.board[en_passant_sq.add(Direction::NorthEast).index()] == Piece::BPawn {
                        should_hash_en_passant = true;
                    } 
                }
            } else {
                if en_passant_sq.get_file() != File::AFile {
                    if position.board.board[en_passant_sq.add(Direction::SouthWest).index()] == Piece::WPawn {
                        should_hash_en_passant = true;
                    } 
                }
                if !should_hash_en_passant && en_passant_sq.get_file() != File::HFile {
                    if position.board.board[en_passant_sq.add(Direction::SouthEast).index()] == Piece::WPawn {
                        should_hash_en_passant = true;
                    } 
                }
            }
            if should_hash_en_passant {
                position.hash ^= zobrist::en_passant(en_passant_sq.get_file());
            }
            hashed_ep_last_move = should_hash_en_passant;
            en_passant_sq
        };
        position.ep_hashed = hashed_ep_last_move;
        position.en_passant = en_passant;

        position.fifty_move_rule = split_fen.get(4).unwrap().parse::<u8>().unwrap();
        position.ply = 2 * (split_fen.get(5).unwrap().parse::<u16>().unwrap() - 1) + if has_turn == Color::Black { 1 } else { 0 };

        position.update_in_check();
        
        return position;
    }

    fn init_add_piece(&mut self, piece: Piece, sq: Square) { // only to be called when setting up the board
        let sq_idx = sq.index();
        let offset = BitBoard::from_sq(sq);
        let piece_idx = piece.index();
        let piece_type = piece.piecetype();
        let piece_color = piece.color();
        
        self.board.bb_piecetype[piece_type.index()] |= offset;
        self.board.bb_color[piece_color.index()] |= offset;
        self.board.board[sq_idx] = piece;
        self.board.piece_count[piece_idx] += 1;

        self.hash ^= zobrist::add_piece(sq, piece);

        self.eval.init_add_piece(&self.board, piece, sq);
    }

    pub fn do_move(&mut self, cmove: Move) -> UndoMoveInfo { // must be a pseudo legal move
        let from_sq = cmove.from_sq();
        let to_sq = cmove.to_sq();
        let moved_piece = self.board.at_sq(from_sq);
        let captured_piece = self.board.at_sq(to_sq);
        let move_type = cmove.movetype();
        let undo_move_info = UndoMoveInfo::create(self.castling_rights, self.en_passant, cmove, captured_piece, self.fifty_move_rule, self.in_check, self.ep_hashed, self.eval);
        self.position_history.push(self.hash);

        debug_assert!(captured_piece.piecetype() != PieceType::King);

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
                if self.castling_rights.any_castling() && (moved_piece.piecetype() == PieceType::King || moved_piece.piecetype() == PieceType::Rook || captured_piece.piecetype() == PieceType::Rook ) { // might have to remove castling rights
                    // king moved
                    if moved_piece.piecetype() == PieceType::King {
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
                    if from_sq.get_rank() == Rank::Rank2 && to_sq.get_rank() == Rank::Rank4 && moved_piece.piecetype() == PieceType::Pawn { // pawn moved two squares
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
                    if from_sq.get_rank() == Rank::Rank7 && to_sq.get_rank() == Rank::Rank5 && moved_piece.piecetype() == PieceType::Pawn { // pawn moved two squares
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
                if captured_piece == Piece::NoPiece && moved_piece.piecetype() != PieceType::Pawn {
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
                let captured_pawn = self.board.at_sq(sq_of_capured_pawn);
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
        let moved_piece = self.board.at_sq(to_sq);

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

    pub fn is_attacked(&self, sq: Square, attacking_side: Color) -> bool {
        let pawn_left;
        let pawn_right;
        let queen;
        let rook;
        let bishop;
        let pawn;
        let impossible_pawn_rank;
        match attacking_side {
            Color::White => {
                pawn_left = Direction::SouthWest;
                pawn_right = Direction::SouthEast;
                queen = Piece::WQueen;
                rook = Piece::WRook;
                bishop = Piece::WBishop;
                pawn = Piece::WPawn;
                impossible_pawn_rank = Rank::Rank1;
            },
            Color::Black => {
                pawn_left = Direction::NorthWest;
                pawn_right = Direction::NorthEast;
                queen = Piece::BQueen;
                rook = Piece::BRook;
                bishop = Piece::BBishop;
                pawn = Piece::BPawn;
                impossible_pawn_rank = Rank::Rank8;
            }
        }

        // kings
        if KING_MASKS[sq.index()] & self.get_color_piecetype_pieces(PieceType::King, attacking_side) != BitBoard::ZERO {
            return true;
        }

        // knights
        if KNIGHT_MASKS[sq.index()] & self.get_color_piecetype_pieces(PieceType::Knight, attacking_side) != BitBoard::ZERO {
            return true;
        }

        // pawns
        if sq.get_rank() != impossible_pawn_rank {
            if sq.get_file() != File::AFile {
                if self.board.at_sq(sq.add(pawn_left)) == pawn { return true }
            }
            if sq.get_file() != File::HFile {
                if self.board.at_sq(sq.add(pawn_right)) == pawn { return true }
            }
        }

        // straights
        // lazy check first
        let straight_attackers = self.get_color_piecetype_pieces(PieceType::Rook, attacking_side) | self.get_color_piecetype_pieces(PieceType::Queen, attacking_side);
        if straight_attackers & ROOK_ATTACK_MASKS[sq.index()] != BitBoard::ZERO {
            let mut curr_pos_i8;
            for direction in Direction::DIRECTIONS_ROOK {
                curr_pos_i8 = sq.to_i8();
                loop {
                    if (direction == Direction::North && curr_pos_i8 > 55)  // edge of board testing
                        || (direction == Direction::East && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                        || (direction == Direction::South && curr_pos_i8 < 8)
                        || (direction == Direction::West && curr_pos_i8 & 0x7 == 0) {
                        break;
                    } 
                    curr_pos_i8 += direction as i8;
                    let curr_sq = Square::from_i8(curr_pos_i8);
                    if self.board.at_sq(curr_sq) == rook || self.board.at_sq(curr_sq) == queen { return true }
                    else if self.board.at_sq(curr_sq) != Piece::NoPiece { break }
                }
            }
        }
        

        // diagonals
        // lazy check first
        let diagonal_attackers = self.get_color_piecetype_pieces(PieceType::Bishop, attacking_side) | self.get_color_piecetype_pieces(PieceType::Queen, attacking_side);
        if diagonal_attackers & BISHOP_ATTACK_MASKS[sq.index()] != BitBoard::ZERO {
            let mut curr_pos_i8;
            for direction in Direction::DIRECTIONS_BISHOP {
                curr_pos_i8 = sq.to_i8();
                loop {
                    if ((direction == Direction::NorthEast  || direction == Direction::NorthWest) && curr_pos_i8 > 55)  // edge of board testing
                        || ((direction == Direction::NorthEast  || direction == Direction::SouthEast) && curr_pos_i8 & 0x7 == 7) // acts as mod 8
                        || ((direction == Direction::SouthEast  || direction == Direction::SouthWest) && curr_pos_i8 < 8)
                        || ((direction == Direction::NorthWest  || direction == Direction::SouthWest) && curr_pos_i8 & 0x7 == 0) {
                        break;
                    } 
                    curr_pos_i8 += direction as i8;
                    let curr_sq = Square::from_i8(curr_pos_i8);
                    if self.board.at_sq(curr_sq) == bishop || self.board.at_sq(curr_sq) == queen { return true }
                    else if self.board.at_sq(curr_sq) != Piece::NoPiece { break }
                }
            }
        }
        false
    }

    fn update_in_check(&mut self) { // checks whether color with has_turn is in check
        let king_sq = self.get_king_sq(self.has_turn);
        self.in_check = self.is_attacked(king_sq, self.has_turn.flip());
    }

    fn add_piece(&mut self, piece: Piece, sq: Square) {
        let sq_idx = sq.index();
        let offset = BitBoard::from_sq(sq);
        let piece_idx = piece.index();
        let piece_type = piece.piecetype();
        let piece_color = piece.color();
        
        self.board.bb_piecetype[piece_type.index()] |= offset;
        self.board.bb_color[piece_color.index()] |= offset;
        self.board.board[sq_idx] = piece;
        self.board.piece_count[piece_idx] += 1;

        self.hash ^= zobrist::add_piece(sq, piece);

        self.eval.add_piece(&self.board, piece, sq);
    }

    fn remove_piece(&mut self, piece: Piece, sq: Square) {
        let sq_idx = sq.index();
        let offset = BitBoard::from_sq(sq);
        let piece_idx = piece.index();
        let piece_type = piece.piecetype();
        let piece_color = piece.color();

        self.board.bb_piecetype[piece_type.index()] ^= offset;
        self.board.bb_color[piece_color.index()] ^= offset;
        self.board.board[sq_idx] = Piece::NoPiece;
        self.board.piece_count[piece_idx] -= 1;

        self.hash ^= zobrist::remove_piece(sq, piece);

        self.eval.remove_piece(&self.board, piece, sq);
    }

    fn move_piece(&mut self, piece: Piece, from_sq: Square, to_sq: Square) {
        let from_sq_idx = from_sq.index();
        let from_offset = BitBoard::from_sq(from_sq);
        let to_sq_idx = to_sq.index();
        let to_offset = BitBoard::from_sq(to_sq);
        let piecetype_idx = piece.piecetype().index();
        let piece_color_idx = piece.color().index();

        self.board.bb_piecetype[piecetype_idx] ^= from_offset;
        self.board.bb_color[piece_color_idx] ^= from_offset;
        self.board.board[from_sq_idx] = Piece::NoPiece;

        self.board.bb_piecetype[piecetype_idx] |= to_offset;
        self.board.bb_color[piece_color_idx] |= to_offset;
        self.board.board[to_sq_idx] = piece;

        self.hash ^= zobrist::move_piece(from_sq, to_sq, piece);

        self.eval.move_piece(&self.board, piece, from_sq, to_sq);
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

    #[inline(always)]
    pub fn get_all_pieces(&self) -> BitBoard {
        self.board.get_all_pieces()
    }

    #[inline(always)]
    pub fn get_color_pieces(&self, color: Color) -> BitBoard {
        self.board.get_color_pieces(color)
    }
    
    #[inline(always)]
    pub fn get_piecetype_pieces(&self, piecetype: PieceType) -> BitBoard {
        self.board.get_piecetype_pieces(piecetype)
    }

    #[inline(always)]
    pub fn get_color_piecetype_pieces(&self, piecetype: PieceType, color: Color) -> BitBoard {
        self.board.get_color_piecetype_pieces(piecetype, color)
    }

    #[inline(always)]
    pub fn get_king_sq(&self, color: Color) -> Square {
        self.board.get_king_sq(color)
    }

    #[inline(always)]
    pub fn get_piece_count(&self, piece: Piece) -> u8 {
        self.board.get_piece_count(piece)
    }
   
    #[inline(always)] 
    pub fn in_check(&self) -> bool {
        self.in_check
    }

    #[inline(always)]
    pub fn side_to_move(&self) -> Color {
        self.has_turn
    }

    #[inline(always)]
    pub fn get_ply(&self) -> u16 {
        self.ply
    }

    #[inline(always)]
    pub fn get_fifty_move_rule(&self) -> u8 {
        self.fifty_move_rule
    }

    #[inline(always)]
    pub fn get_ep_sq(&self) -> Square {
        self.en_passant
    }

    #[inline(always)]
    pub fn get_castling_rights(&self) -> CastlingRights {
        self.castling_rights
    }

    #[inline(always)]
    pub fn at_sq(&self, sq: Square) -> Piece {
        self.board.at_sq(sq)
    }

    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for rank in (0..8).rev() {
            for file in 0..8 {
                s += self.board.at_sq(Square::from_u8(file + rank * 8)).to_string();
            }
            s += "\n";
        }
        s
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        // board
        let mut empty_counter: u8;
        for rank in (0..8).rev() {
            empty_counter = 0;
            for file in 0..8 {
                if self.board.at_sq(Square::from_u8(rank * 8 + file)) == Piece::NoPiece {
                    empty_counter += 1
                } else {
                    if empty_counter != 0 {
                        fen += &empty_counter.to_string();
                    }
                    fen += self.board.at_sq(Square::from_u8(rank * 8 + file)).to_string();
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
