use crate::gce::board::types::*;

pub(crate) struct NormalBoard {

    board: [Piece; 64],
    has_turn: Color,
    castling_rights: CastlingRights,
    en_passant: Square,
    fifty_move_rule: u8, // moves since pawn push or capture
    half_move_count: u16
    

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

        NormalBoard {
            board,
            has_turn,
            castling_rights: castling_rights,
            en_passant,
            fifty_move_rule,
            half_move_count
        }

    }

    pub fn do_move(&mut self, cmove: Move) { // must be a legal move
        self.half_move_count += 1;
        self.fifty_move_rule += 1;

        match cmove.movetype() {
            MoveType::Normal => {},
            MoveType::Castling => {
                self.board[cmove.to_sq().index()] = self.board[cmove.from_sq().index()];
                self.board[cmove.from_sq().index()] = Piece::NoPiece;
                
                match cmove {
                    Move::WHITE_KINGSIDE_CASTLE  => {
                        self.board[Square::F1.index()] = self.board[Square::H1.index()];
                        self.board[Square::H1.index()] = Piece::NoPiece
                    }
                    Move::WHITE_QUEENSIDE_CASTLE => {
                        self.board[Square::D1.index()] = self.board[Square::A1.index()];
                        self.board[Square::A1.index()] = Piece::NoPiece
                    }
                    Move::BLACK_KINGSIDE_CASTLE  => {
                        self.board[Square::F8.index()] = self.board[Square::H8.index()];
                        self.board[Square::H8.index()] = Piece::NoPiece
                    }
                    Move::BLACK_QUEENSIDE_CASTLE => {
                        self.board[Square::D8.index()] = self.board[Square::A8.index()];
                        self.board[Square::A8.index()] = Piece::NoPiece
                    }
                    _ => panic!("Somehow in Castling Move type, without move being on of the four castles")
                }
            },
            MoveType::Promotion => {},
            MoveType::EnPassant => {}
        }
    }

    pub fn undo_move() {
        // TODO
    }

    fn compute_attacked_sqs() {

    }

    pub fn side_to_move(&self) -> Color {
        self.has_turn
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
        fen += &(self.half_move_count / 2 + 1).to_string();
        fen
    }

}

