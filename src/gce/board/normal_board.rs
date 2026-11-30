use crate::gce::board::types::*;
use crate::gce::moves::move_generation::*;

#[derive(Clone)]
pub(crate) struct NormalBoard {

    board: [Piece; 64],
    has_turn: Color,
    castling_rights: CastlingRights,
    en_passant: Square,
    fifty_move_rule: u8, // moves since pawn push or capture
    ply: u16,
    in_check: bool, // is side that has to move now in check

    white_king: Square,
    black_king: Square,
    white_pieces: [Square; 16],
    black_pieces: [Square; 16]

}

impl NormalBoard {

    pub fn new() -> NormalBoard {
        NormalBoard::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    }

    pub fn from_fen(fen: &str) -> NormalBoard {
        let split_fen: Vec<&str> = fen.split(" ").collect();
        let mut board: [Piece; 64] = [Piece::NoPiece; 64];
        let board_fen: Vec<&str> = split_fen.get(0).unwrap().split("/").collect();
        let mut sub_fen;
        let mut file: usize;
        for (rank, i) in board_fen.iter().enumerate() {
            sub_fen = i.chars();
            file = 0;
            for sub_str in sub_fen {
                if "rnbqkpRNBQKP".contains(sub_str){
                    board[file + (7 - rank) * 8] = Piece::from_string(sub_str);
                    file += 1;
                } else if "12345678".contains(sub_str) {
                    file += sub_str as usize - 48;
                }
            }
        }

        let has_turn = match *split_fen.get(1).unwrap() {
            "w" => Color::White,
            "b" => Color::Black,
            _ => panic!("Fehler im FEN!")
        };
        
        let castling_rights = CastlingRights::from_fen_string(split_fen.get(2).unwrap().to_string());

        let en_passant = if *split_fen.get(3).unwrap() == "-" {
            Square::NONE
        } else {
            Square::from_string(split_fen.get(3).unwrap().to_string())
        };
        let fifty_move_rule = split_fen.get(4).unwrap().parse::<u8>().unwrap();
        let half_move_count = 2 * (split_fen.get(5).unwrap().parse::<u16>().unwrap() - 1) + if has_turn == Color::Black { 1 } else { 0 };
        let in_check = false;

        for piece in board {
            if piece.color() == Color::White {
                
            }
        }

        let mut board = NormalBoard {
            board,
            has_turn,
            castling_rights: castling_rights,
            en_passant,
            fifty_move_rule,
            ply: half_move_count,
            in_check,
        };
        board.update_in_check();
        board


    }

    pub fn do_move(&mut self, cmove: Move) -> UndoMoveInfo { // must be a pseudo legal move
        let captured_piece = self.board[cmove.to_sq().index()];
        let undo_move_info = UndoMoveInfo::create(self.castling_rights, self.en_passant, cmove, captured_piece, self.fifty_move_rule, self.in_check);
        match cmove.movetype() {
            MoveType::Normal => {
                self.board[cmove.to_sq().index()] = self.board[cmove.from_sq().index()];
                self.board[cmove.from_sq().index()] = Piece::NoPiece;
                if self.castling_rights.any_castling() && (self.board[cmove.to_sq().index()].piecetype() == PieceType::King || self.board[cmove.to_sq().index()].piecetype() == PieceType::Rook || captured_piece.piecetype() == PieceType::Rook ) { // might have to remove castling rights
                    // king moved
                    if self.board[cmove.to_sq().index()].piecetype() == PieceType::King {
                        if self.has_turn == Color::White {
                            self.castling_rights = self.castling_rights.remove_white_castling();
                        } else {
                            self.castling_rights = self.castling_rights.remove_black_castling();
                        }
                    }
                    
                    // rook moved or captured
                    if cmove.to_sq() == Square::H1 || cmove.from_sq() == Square::H1  { 
                        self.castling_rights = self.castling_rights.remove_white_kingside_castling();
                    }
                    if cmove.to_sq() == Square::A1 || cmove.from_sq() == Square::A1  { 
                        self.castling_rights = self.castling_rights.remove_white_queenside_castling();
                    }
                    if cmove.to_sq() == Square::H8 || cmove.from_sq() == Square::H8  { 
                        self.castling_rights = self.castling_rights.remove_black_kingside_castling();
                    }
                    if cmove.to_sq() == Square::A8 || cmove.from_sq() == Square::A8  { 
                        self.castling_rights = self.castling_rights.remove_black_queenside_castling();
                    }
                }
                if self.has_turn == Color::White { // en passant check
                    if cmove.from_sq().get_rank() == Rank::Rank2 && cmove.to_sq().get_rank() == Rank::Rank4 && self.board[cmove.to_sq().index()].piecetype() == PieceType::Pawn { // pawn moved two squares
                        self.en_passant = cmove.from_sq().add(Direction::North);
                    } else {
                        self.en_passant = Square::NONE;
                    }
                } else {
                    if cmove.from_sq().get_rank() == Rank::Rank7 && cmove.to_sq().get_rank() == Rank::Rank5 && self.board[cmove.to_sq().index()].piecetype() == PieceType::Pawn { // pawn moved two squares
                        self.en_passant = cmove.from_sq().add(Direction::South);
                    } else {
                        self.en_passant = Square::NONE;
                    }
                }
                if captured_piece == Piece::NoPiece && self.board[cmove.to_sq().index()].piecetype() != PieceType::Pawn {
                    self.fifty_move_rule += 1;
                } else {
                    self.fifty_move_rule = 0;
                }
            },
            MoveType::Castling => {
                self.board[cmove.to_sq().index()] = self.board[cmove.from_sq().index()];
                self.board[cmove.from_sq().index()] = Piece::NoPiece;
                
                match cmove {
                    Move::WHITE_KINGSIDE_CASTLE  => {
                        self.board[Square::F1.index()] = self.board[Square::H1.index()];
                        self.board[Square::H1.index()] = Piece::NoPiece;
                        self.castling_rights = self.castling_rights.remove_white_castling();
                    }
                    Move::WHITE_QUEENSIDE_CASTLE => {
                        self.board[Square::D1.index()] = self.board[Square::A1.index()];
                        self.board[Square::A1.index()] = Piece::NoPiece;
                        self.castling_rights = self.castling_rights.remove_white_castling();
                    }
                    Move::BLACK_KINGSIDE_CASTLE  => {
                        self.board[Square::F8.index()] = self.board[Square::H8.index()];
                        self.board[Square::H8.index()] = Piece::NoPiece;
                        self.castling_rights = self.castling_rights.remove_black_castling();
                    }
                    Move::BLACK_QUEENSIDE_CASTLE => {
                        self.board[Square::D8.index()] = self.board[Square::A8.index()];
                        self.board[Square::A8.index()] = Piece::NoPiece;
                        self.castling_rights = self.castling_rights.remove_black_castling();
                    }
                    _ => panic!("Somehow in Castling Move type, without move being on of the four castles")
                }
                self.en_passant = Square::NONE;
                self.fifty_move_rule += 1;
            },
            MoveType::Promotion => {
                let promotion_piece = Piece::from_type_and_color(cmove.get_promotion_piece(), self.has_turn);
                self.board[cmove.to_sq().index()] = promotion_piece;
                self.board[cmove.from_sq().index()] = Piece::NoPiece;
                self.en_passant = Square::NONE;
                // castle rights
                if captured_piece.piecetype() == PieceType::Rook {
                    if cmove.to_sq() == Square::H1  { 
                        self.castling_rights = self.castling_rights.remove_white_kingside_castling();
                    }
                    if cmove.to_sq() == Square::A1  { 
                        self.castling_rights = self.castling_rights.remove_white_queenside_castling();
                    }
                    if cmove.to_sq() == Square::H8 { 
                        self.castling_rights = self.castling_rights.remove_black_kingside_castling();
                    }
                    if cmove.to_sq() == Square::A8  { 
                        self.castling_rights = self.castling_rights.remove_black_queenside_castling();
                    }
                }
                self.fifty_move_rule = 0;
            },
            MoveType::EnPassant => {
                self.board[cmove.to_sq().index()] = self.board[cmove.from_sq().index()];
                self.board[cmove.from_sq().index()] = Piece::NoPiece;

                let capured_pawn = self.en_passant.add(if self.has_turn == Color::White {Direction::South} else {Direction::North});
                self.board[capured_pawn.index()] = Piece::NoPiece;
                self.en_passant = Square::NONE;
                self.fifty_move_rule = 0;
            }
        }
        self.ply += 1;
        self.has_turn = if self.has_turn == Color::White {Color::Black} else {Color::White};
        self.update_in_check();
        undo_move_info
    }

    pub fn undo_move(&mut self, undo_move_info: UndoMoveInfo) {
        let captured_piece = undo_move_info.get_captured_piece();
        let cmove = undo_move_info.get_cmove();

        self.en_passant = undo_move_info.get_enpassant_before();
        self.castling_rights = undo_move_info.get_castling_rights();
        self.fifty_move_rule = undo_move_info.get_fifty_move_rule();
        self.in_check = undo_move_info.in_check();

        match cmove.movetype() {
            MoveType::Normal => {
                self.board[cmove.from_sq().index()] = self.board[cmove.to_sq().index()];
                self.board[cmove.to_sq().index()] = captured_piece;
            },
            MoveType::Castling => {
                self.board[cmove.from_sq().index()] = self.board[cmove.to_sq().index()];
                self.board[cmove.to_sq().index()] = captured_piece;
                if self.has_turn == Color::Black { // white moved
                    if cmove.to_sq() == Square::G1 { // was kingside castle
                        self.board[Square::H1.index()] = Piece::WRook;
                        self.board[Square::F1.index()] = Piece::NoPiece;
                    } else { // was queenside castle
                        self.board[Square::A1.index()] = Piece::WRook;
                        self.board[Square::D1.index()] = Piece::NoPiece;
                    }
                } else { // black moved
                    if cmove.to_sq() == Square::G8 { // was kingside castle
                        self.board[Square::H8.index()] = Piece::BRook;
                        self.board[Square::F8.index()] = Piece::NoPiece;
                    } else { // was queenside castle
                        self.board[Square::A8.index()] = Piece::BRook;
                        self.board[Square::D8.index()] = Piece::NoPiece;
                    }
                }
            },
            MoveType::EnPassant => {
                self.board[cmove.from_sq().index()] = self.board[cmove.to_sq().index()];
                self.board[cmove.to_sq().index()] = captured_piece;
                if self.has_turn == Color::Black { // white moved
                    self.board[self.en_passant.add(Direction::South).index()] = Piece::BPawn;
                } else { // black moved
                    self.board[self.en_passant.add(Direction::North).index()] = Piece::WPawn;
                }
            },
            MoveType::Promotion => {
                self.board[cmove.from_sq().index()] = if self.has_turn == Color::Black {Piece::WPawn} else {Piece::BPawn};
                self.board[cmove.to_sq().index()] = captured_piece;
            },
        }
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
                if square.add(pawn_right).index() > 63 {
                    println!("{}", self.to_fen());
                    println!("{}", square.to_string());
                }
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
            let king_sq = self.get_sq_of(Piece::WKing)[0];
            self.is_attacked(king_sq, Color::Black)
        } else {
            let king_sq = self.get_sq_of(Piece::BKing)[0];
            self.is_attacked(king_sq, Color::White)
        }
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

    pub fn get_sq_of(&self, piece: Piece) -> Vec<Square> {
        let mut pieces: Vec<Square>;
        if piece.piecetype() == PieceType::Pawn {
            pieces = Vec::with_capacity(8)
        } else {
            pieces = Vec::with_capacity(2);
        }
        let mut index: u8 = 0;
        for piece_on_board in self.board {
            if piece_on_board == piece {
                pieces.push(Square::from_u8(index));
            }
            index += 1;
        }
        pieces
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

}

