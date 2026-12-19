use std::sync::{Arc, atomic::AtomicBool};

use crate::gce::{board::normal_board::Position, eval::evaluator::Eval, moves::{move_generation::MOVE_ARRAY_SIZE, move_generator::MoveGenerator}};

// piece encoded as [3 unused bits][1 color bit][3 piecetype bit]
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    NoPiece = 0,
    WPawn = 1, BPawn = 9,
    WKnight = 2, BKnight = 10,
    WBishop = 3, BBishop = 11,
    WRook = 4, BRook = 12,
    WQueen = 5, BQueen = 13,
    WKing = 6, BKing = 14
}

impl Piece {
    pub const NOT_ALL_PIECES: [Piece; 8] = [Piece::WKnight, Piece::WBishop, Piece::WRook, Piece::WQueen, 
                                            Piece::BKnight, Piece::BBishop, Piece::BRook, Piece::BQueen];
    pub const PIECES: [Piece; 12] = [Piece::WPawn, Piece::WKing, Piece::WBishop, Piece::WRook, Piece::WQueen, Piece::WKing, 
                                     Piece::BPawn, Piece::BKing, Piece::BBishop, Piece::BRook, Piece::BQueen, Piece::BKing];

    pub fn from_type_and_color(piecetype: PieceType, color: Color) -> Piece {
        Piece::from_u8(((color as u8) << 3) | (piecetype as u8))
    }

    pub fn piecetype(self) -> PieceType {
        PieceType::from_u8((self as u8) & 0b111)
    }
    
    pub fn color(self) -> Color {
        Color::from_u8(self as u8 >> 3)
    }
    
    pub fn from_string(c: char) -> Piece {
        match c.to_string().as_str() {
            "p" => Piece::BPawn,
            "P" => Piece::WPawn,
            "n" => Piece::BKnight,
            "N" => Piece::WKnight,
            "b" => Piece::BBishop,
            "B" => Piece::WBishop,
            "r" => Piece::BRook,
            "R" => Piece::WRook,
            "q" => Piece::BQueen,
            "Q" => Piece::WQueen,
            "k" => Piece::BKing,
            "K" => Piece::WKing,
            &_ => panic!("Unknown piece: {}", c)

        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_u8(piece: u8) -> Piece {
        match piece {
            0 => Piece::NoPiece,
            1 => Piece::WPawn,
            2 => Piece::WKnight,
            3 => Piece::WBishop,
            4 => Piece::WRook,
            5 => Piece::WQueen,
            6 => Piece::WKing,
            9 => Piece::BPawn,
            10 => Piece::BKnight,
            11 => Piece::BBishop,
            12 => Piece::BRook,
            13 => Piece::BQueen,
            14 => Piece::BKing,
            _ => { panic!("Invalid piece: {}", piece); }
        }
    }

    pub fn to_string(&self) -> &str {
        match self {
            Piece::NoPiece => " ",
            Piece::WPawn => "P",
            Piece::BPawn => "p",
            Piece::WKnight => "N",
            Piece::BKnight => "n",
            Piece::WBishop => "B",
            Piece::BBishop => "b",
            Piece::WRook => "R",
            Piece::BRook => "r",
            Piece::WQueen => "Q",
            Piece::BQueen => "q",
            Piece::WKing => "K",
            Piece::BKing => "k"
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PieceType {
    NoPieceType = 0,
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen  = 5,
    King = 6
}


impl PieceType {
    pub fn from_u8(piecetype: u8) -> PieceType {
        match piecetype {
            0 => PieceType::NoPieceType,
            1 => PieceType::Pawn,
            2 => PieceType::Knight,
            3 => PieceType::Bishop,
            4 => PieceType::Rook,
            5 => PieceType::Queen,
            6 => PieceType::King,
            _ => panic!("Invalid Piecetype, {}", piecetype)
        }
    }
    
    pub fn from_string(piece: String) -> u16 {
        match piece.to_lowercase().as_str() {
            "p" => 1,
            "n" => 2,
            "b" => 3,
            "r" => 4,
            "q" => 5,
            "k" => 6,
            _ => panic!("Unknown Piecetype: {}", piece)
        }
    }

    pub fn to_string(self) -> String {
        match self {
            PieceType::NoPieceType => "X",
            PieceType::Pawn => "p",
            PieceType::Knight => "n",
            PieceType::Bishop => "b",
            PieceType::Rook => "r",
            PieceType::Queen => "q",
            PieceType::King => "k"
        }.to_string()
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    White = 0,
    Black = 1
}

impl Color {
    pub fn from_u8(color: u8) -> Color {
        match color {
            0 => Color::White,
            1 => Color::Black,
            _ => panic!("Invalid Color: {}", color)
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum File {
    AFile,
    BFile,
    CFile,
    DFile,
    EFile,
    FFile,
    GFile,
    HFile
}

impl File {
    pub fn from_u8(file: u8) -> File {
        match file {
            0 => File::AFile,
            1 => File::BFile,
            2 => File::CFile,
            3 => File::DFile,
            4 => File::EFile,
            5 => File::FFile,
            6 => File::GFile,
            7 => File::HFile,
            _ => panic!("Invalid File: {}", file),
        }
    }

    pub fn from_string(file: String) -> File {
        match file.to_lowercase().as_str() {
            "a" => File::AFile,
            "b" => File::BFile,
            "c" => File::CFile,
            "d" => File::DFile,
            "e" => File::EFile,
            "f" => File::FFile,
            "g" => File::GFile,
            "h" => File::HFile,
            _ => panic!("Invalid File: {}", file),
        }
    }

    pub fn to_string(file: File) -> String {
        match file {
            File::AFile => "a",
            File::BFile => "b",
            File::CFile => "c",
            File::DFile => "d",
            File::EFile => "e",
            File::FFile => "f",
            File::GFile => "g",
            File::HFile => "h"
        }.to_string()
    }

    pub fn file_of(sq: Square) -> File {
        File::from_u8(sq.0 & 0b111)
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rank {
    Rank1,
    Rank2,
    Rank3,
    Rank4,
    Rank5,
    Rank6,
    Rank7,
    Rank8
}

impl Rank {
    pub fn from_u8(rank: u8) -> Rank {
        match rank {
            0 => Rank::Rank1,
            1 => Rank::Rank2,
            2 => Rank::Rank3,
            3 => Rank::Rank4,
            4 => Rank::Rank5,
            5 => Rank::Rank6,
            6 => Rank::Rank7,
            7 => Rank::Rank8,
            _ => panic!("Invalid Rank: {}", rank),
        }
    }

    pub fn from_string(rank: String) -> Rank {
        match rank.to_lowercase().as_str() {
            "1" => Rank::Rank1,
            "2" => Rank::Rank2,
            "3" => Rank::Rank3,
            "4" => Rank::Rank4,
            "5" => Rank::Rank5,
            "6" => Rank::Rank6,
            "7" => Rank::Rank7,
            "8" => Rank::Rank8,
            _ => panic!("Invalid Rank: {}", rank),
        }
    }

    pub fn to_string(rank: Rank) -> String {
        if (rank as u8) < 8 {
            ((rank as u8) + 1).to_string()
        } else {
            panic!("Invalid Rank: {}", rank as u8)
        }

    }

    pub fn rank_of(sq: Square) -> Rank {
        Rank::from_u8(sq.0 >> 3)
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square(u8);

// Encoded as numbers starting from A1 to H8. Note that NONE is needed for En Passant, but this should never index into the board of course.
impl Square {
    pub const NONE: Self = Self(64);

    pub const A1: Self = Self(0);
    pub const B1: Self = Self(1);
    pub const C1: Self = Self(2);
    pub const D1: Self = Self(3);
    pub const E1: Self = Self(4);
    pub const F1: Self = Self(5);
    pub const G1: Self = Self(6);
    pub const H1: Self = Self(7);

    pub const A2: Self = Self(8);
    pub const B2: Self = Self(9);
    pub const C2: Self = Self(10);
    pub const D2: Self = Self(11);
    pub const E2: Self = Self(12);
    pub const F2: Self = Self(13);
    pub const G2: Self = Self(14);
    pub const H2: Self = Self(15);

    pub const A3: Self = Self(16);
    pub const B3: Self = Self(17);
    pub const C3: Self = Self(18);
    pub const D3: Self = Self(19);
    pub const E3: Self = Self(20);
    pub const F3: Self = Self(21);
    pub const G3: Self = Self(22);
    pub const H3: Self = Self(23);

    pub const A4: Self = Self(24);
    pub const B4: Self = Self(25);
    pub const C4: Self = Self(26);
    pub const D4: Self = Self(27);
    pub const E4: Self = Self(28);
    pub const F4: Self = Self(29);
    pub const G4: Self = Self(30);
    pub const H4: Self = Self(31);

    pub const A5: Self = Self(32);
    pub const B5: Self = Self(33);
    pub const C5: Self = Self(34);
    pub const D5: Self = Self(35);
    pub const E5: Self = Self(36);
    pub const F5: Self = Self(37);
    pub const G5: Self = Self(38);
    pub const H5: Self = Self(39);

    pub const A6: Self = Self(40);
    pub const B6: Self = Self(41);
    pub const C6: Self = Self(42);
    pub const D6: Self = Self(43);
    pub const E6: Self = Self(44);
    pub const F6: Self = Self(45);
    pub const G6: Self = Self(46);
    pub const H6: Self = Self(47);

    pub const A7: Self = Self(48);
    pub const B7: Self = Self(49);
    pub const C7: Self = Self(50);
    pub const D7: Self = Self(51);
    pub const E7: Self = Self(52);
    pub const F7: Self = Self(53);
    pub const G7: Self = Self(54);
    pub const H7: Self = Self(55);

    pub const A8: Self = Self(56);
    pub const B8: Self = Self(57);
    pub const C8: Self = Self(58);
    pub const D8: Self = Self(59);
    pub const E8: Self = Self(60);
    pub const F8: Self = Self(61);
    pub const G8: Self = Self(62);
    pub const H8: Self = Self(63);

    pub fn from_u8(sq: u8) -> Square {
        Square(sq)
    }

    pub fn to_u8(self) -> u8 {
        self.0
    }

    pub fn from_i8(sq: i8) -> Square {
        Square(sq as u8)
    }

    pub fn to_i8(self) -> i8 {
        self.0 as i8
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }

    pub fn get_file(self) -> File {
        File::from_u8(self.0 & 7) // acts as mod 8
    }

    pub fn get_rank(self) -> Rank {
        Rank::from_u8(self.0 >> 3)
    }

    pub fn get_file_rank(self) -> (File, Rank) {
        (File::from_u8(self.0 & 7), Rank::from_u8(self.0 >> 3))
    }

    pub fn add(self, dir: Direction) -> Square {
        Square::from_u8((self.0 as i8 + dir as i8) as u8)
    }

    pub fn sub(self, dir: Direction) -> Square {
        Square::from_u8((self.0 as i8 - dir as i8) as u8)
    }

    pub fn from_string(sq: String) -> Square { // sq soll sowas wie e3 sein, also "file""rank"
        let file = File::from_string(sq.chars().nth(0).unwrap().to_string());
        let rank = Rank::from_string(sq.chars().nth(1).unwrap().to_string());
        Square((file as u8) + (rank as u8) * 8)
    }

    pub fn to_string(self) -> String {
        File::to_string(File::file_of(self)) + &Rank::to_string(Rank::rank_of(self))
    }
}

// A move is encoded as
// 0b00000000 00000000
// [2 bits of movetype][2 bits for promotion piece][6bits of from_sq][6 bits of to_sq]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move(u16);
pub const MOVE_NONE: Move = Move(0);

impl Move {

    pub const WHITE_KINGSIDE_CASTLE:  Move = Move((MoveType::Castling as u16) | ((Square::E1.0 as u16) << 6) | (Square::G1.0 as u16));
    pub const WHITE_QUEENSIDE_CASTLE: Move = Move((MoveType::Castling as u16) | ((Square::E1.0 as u16) << 6) | (Square::C1.0 as u16));
    pub const BLACK_KINGSIDE_CASTLE:  Move = Move((MoveType::Castling as u16) | ((Square::E8.0 as u16) << 6) | (Square::G8.0 as u16));
    pub const BLACK_QUEENSIDE_CASTLE: Move = Move((MoveType::Castling as u16) | ((Square::E8.0 as u16) << 6) | (Square::C8.0 as u16));

    pub fn from_string(board: &mut Position, move_string: String) -> Move {
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index = 0;
        let mut move_generator = MoveGenerator::new();
        move_generator.generate_legal_moves(board, &mut move_list, &mut index);
        for i in 0..index {
            if move_list[i].to_string() == move_string {
                return move_list[i];
            }
        }
        MOVE_NONE
    }

    pub fn to_string(self) -> String {
        let mut move_string = self.from_sq().to_string();
        move_string += &self.to_sq().to_string();
        if self.0 & 0b11 << 14 ==  MoveType::Promotion as u16 {
            let piecetype = PieceType::from_u8((((self.0 >> 12) & 3) + 2) as u8).to_string();
            move_string += &piecetype;
             
        }
        move_string
    }

    pub fn make_move(from_sq: Square, to_sq: Square) -> Move {
        Move( ((from_sq.0 as u16) << 6) | (to_sq.0 as u16) )
    }

    pub fn make_move_promotion(from_sq: Square, to_sq: Square, piecetype: PieceType) -> Move {
        Move( (MoveType::Promotion as u16) | ((piecetype as u16 - 2) << 12) | ((from_sq.0 as u16) << 6) | (to_sq.0 as u16) )
    }

    pub fn make_move_enpassant(from_sq: Square, to_sq: Square) -> Move {
        Move( (MoveType::EnPassant as u16) | ((from_sq.0 as u16) << 6) | (to_sq.0 as u16) )
    }

    pub fn make_move_castling(from_sq: Square, to_sq: Square) -> Move {
        Move( (MoveType::Castling as u16) | ((from_sq.0 as u16) << 6) | (to_sq.0 as u16) )
    }

    pub fn get_promotion_piece(self) -> PieceType {
        PieceType::from_u8((((self.0 >> 12) & 0b11) + 2) as u8)
    }

    pub fn from_sq(self) -> Square {
        Square(((self.0 >> 6) & 0x3F) as u8 )
    }

    pub fn to_sq(self) -> Square {
        Square((self.0 & 0x3F) as u8)
    }

    pub fn movetype(self) -> MoveType {
        MoveType::from_u16(self.0 & (3 << 14))
    }

}

#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MoveType {
    Normal    = 0 << 14,
    Promotion = 1 << 14,
    EnPassant = 2 << 14,
    Castling  = 3 << 14
}

pub const NORMAL:       u16 = 0 << 14;
pub const PROMOTION:    u16 = 1 << 14;
pub const ENPASSANT:    u16 = 2 << 14;
pub const CASTLING:     u16 = 3 << 14;

impl MoveType {
    pub fn from_u16(movetype: u16) -> MoveType {
        match movetype {
            NORMAL => MoveType::Normal,
            PROMOTION => MoveType::Promotion,
            ENPASSANT => MoveType::EnPassant,
            CASTLING => MoveType::Castling,
            _ => panic!("Invalid Movetype: {}", movetype)
        }
    }
}

#[repr(i8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North = 8,
    East = 1,
    South = -8,
    West = -1,
    NorthEast = 9,
    SouthEast = -7,
    SouthWest = -9,
    NorthWest = 7,
    NorthNorth = 16,
    SouthSouth = -16,
    // Knight
    NorthNorthEast = 17,
    EastNorthEast = 10,
    EastSouthEast = -6,
    SouthSouthEast = -15,
    SouthSouthWest = -17,
    WestSouthWest = -10,
    WestNorthWest = 6,
    NorthNorthWest = 15,
}

impl Direction {
    pub const DIRECTIONS_QUEEN_I8: [i8; 8] = [Direction::North as i8, Direction::East as i8, Direction::South as i8, Direction::West as i8, Direction::NorthEast as i8, Direction::SouthEast as i8, Direction::SouthWest as i8, Direction::NorthWest as i8];
    pub const DIRECTIONS_BISHOP_I8: [i8; 4] = [Direction::NorthEast as i8, Direction::SouthEast as i8, Direction::SouthWest as i8, Direction::NorthWest as i8];
    pub const DIRECTIONS_ROOK_I8: [i8; 4] = [Direction::North as i8, Direction::East as i8, Direction::South as i8, Direction::West as i8];
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CastlingRights {
    NoCastling = 0,
    WhiteOO    = 0b0001,
    WhiteOOO   = 0b0010,
    BlackOO    = 0b0100,
    BlackOOO   = 0b1000,
    KingSide   = 0b0101,
    QueenSide  = 0b1010,
    WhiteCastling = 0b0011,
    BlackCastling = 0b1100,
    AnyCastling= 0b1111,

    // other
    Kq  = 0b1001,
    Qk  = 0b0110,
    KQk = 0b0111,
    KQq = 0b1011,
    Kkq = 0b1101,
    Qkq = 0b1110
}

impl CastlingRights {
    pub fn from_u8(cr: u8) -> CastlingRights {
        match cr {
            0 => CastlingRights::NoCastling,
            0b0001 => CastlingRights::WhiteOO,
            0b0010 => CastlingRights::WhiteOOO,
            0b0100 => CastlingRights::BlackOO,
            0b1000 => CastlingRights::BlackOOO,
            0b0101 => CastlingRights::KingSide,
            0b1010 => CastlingRights::QueenSide,
            0b0011 => CastlingRights::WhiteCastling,
            0b1100 => CastlingRights::BlackCastling,
            0b1111 => CastlingRights::AnyCastling,
            0b1001 => CastlingRights::Kq,
            0b0110 => CastlingRights::Qk,
            0b0111 => CastlingRights::KQk,
            0b1011 => CastlingRights::KQq,
            0b1101 => CastlingRights::Kkq,
            0b1110 => CastlingRights::Qkq,
            
            _ => panic!("Invalid Castlingtype, {}", cr)
        }
    }

    pub fn from_fen_string(cr: String) -> CastlingRights {
        if cr == "-" {
            CastlingRights::NoCastling
        } else {
            let mut castling_rights_u8 = CastlingRights::NoCastling as u8;
            for right in cr.split("") {
                match right {
                    "K" => castling_rights_u8 |= CastlingRights::WhiteOO as u8,
                    "Q" => castling_rights_u8 |= CastlingRights::WhiteOOO as u8,
                    "k" => castling_rights_u8 |= CastlingRights::BlackOO as u8,
                    "q" => castling_rights_u8 |= CastlingRights::BlackOOO as u8,
                    "" => {/*Wenn man KQkq splittet kommt "", "K", ... , "" raus dewegen das hier*/}
                    _ => panic!("Fehler im FEN! Castlingright: \"{}\"", right)
                }
            }
            CastlingRights::from_u8(castling_rights_u8)
        }  
    }

    pub fn any_castling(self) -> bool {
        (self as u8) != 0
    }

    pub fn any_white_castling(self) -> bool {
        (self as u8) & 0b0011 != 0
    }

    pub fn any_black_castling(self) -> bool {
        (self as u8) & 0b1100 != 0
    }

    pub fn can_white_kingside_castle(self) -> bool {
        (self as u8) & 0b0001 != 0
    }

    pub fn can_black_kingside_castle(self) -> bool {
        (self as u8) & 0b0100 != 0
    }

    pub fn can_white_queenside_castle(self) -> bool {
        (self as u8) & 0b0010 != 0
    }

    pub fn can_black_queenside_castle(self) -> bool {
        (self as u8) & 0b1000 != 0
    }

    pub fn remove_white_castling(self) -> CastlingRights {
        CastlingRights::from_u8((self as u8) & 0b1100)
    }

    pub fn remove_black_castling(self) -> CastlingRights {
        CastlingRights::from_u8((self as u8) & 0b0011)
    }

    pub fn remove_white_kingside_castling(self) -> CastlingRights {
        CastlingRights::from_u8((self as u8) & 0b1110)
    }

    pub fn remove_black_kingside_castling(self) -> CastlingRights {
        CastlingRights::from_u8((self as u8) & 0b1011)
    }

    pub fn remove_white_queenside_castling(self) -> CastlingRights {
        CastlingRights::from_u8((self as u8) & 0b1101)
    }

    pub fn remove_black_queenside_castling(self) -> CastlingRights {
        CastlingRights::from_u8((self as u8) & 0b0111)
    }
    
    pub fn to_fen(self) -> String {
        if self == CastlingRights::NoCastling {
            return "-".to_string()
        }
        let mut fen = String::new();
        fen += if CastlingRights::WhiteOO   as u8 & self as u8 != 0 { "K" } else { "" };
        fen += if CastlingRights::WhiteOOO  as u8 & self as u8 != 0 { "Q" } else { "" };
        fen += if CastlingRights::BlackOO   as u8 & self as u8 != 0 { "k" } else { "" };
        fen += if CastlingRights::BlackOOO  as u8 & self as u8 != 0 { "q" } else { "" };
        
        fen
    }
    
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UndoMoveInfo(CastlingRights, Square, Move, Piece, u8, bool, bool, Eval);

impl UndoMoveInfo {
    pub fn create(castling_rights_before: CastlingRights, enpassant_before: Square, cmove: Move, captured_piece: Piece, fifty_move_rule: u8, in_check: bool, hashed_ep: bool, eval: Eval) -> UndoMoveInfo {
        UndoMoveInfo(castling_rights_before, enpassant_before, cmove, captured_piece, fifty_move_rule, in_check, hashed_ep, eval)
    }

    pub fn get_castling_rights(self) -> CastlingRights {
        self.0
    }

    pub fn get_ep_eq(self) -> Square {
        self.1
    }

    pub fn get_cmove(self) -> Move {
        self.2
    }

    pub fn get_captured_piece(self) -> Piece {
        self.3
    }

    pub fn get_fifty_move_rule(self) -> u8 {
        self.4
    }

    pub fn in_check(self) -> bool {
        self.5
    }

    pub fn get_hashed_ep(self) -> bool {
        self.6
    }

    pub fn get_eval(self) -> Eval {
        self.7
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct MoveEval(Move, i32);

impl MoveEval {
    pub fn create(cmove: Move, eval: i32) -> MoveEval {
        MoveEval(cmove, eval)
    }

    pub fn get_cmove(&self) -> Move {
        self.0
    }

    pub fn get_eval(&self) -> i32 {
        self.1
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariationEval(Vec<Move>, i32);

pub const VARIATION_EVAL_NONE: VariationEval = VariationEval(Vec::new(), 0);

impl VariationEval {
    pub fn create(cmove: Vec<Move>, eval: i32) -> VariationEval {
        VariationEval(cmove, eval)
    }

    pub fn get_cmove(&self) -> &Vec<Move> {
        &self.0
    }

    pub fn push_move(&mut self, cmove: Move, eval: i32) {
        self.0.push(cmove);
        self.1 = eval;
    }

    pub fn get_eval(&self) -> i32 {
        self.1
    }

    pub fn flip(&mut self) {
        self.1 = -self.1;
    }

    pub fn prepend_move(&mut self, cmove: Move) {
        self.0.insert(0, cmove);
    }

    pub fn get_first_move(&self) -> Option<&Move> {
        self.0.first()
    }

    pub fn to_string(&self) -> String {
        let mut s = format!("Eval: {}, ", self.1);
        for cmove in &self.0 {
            s += &cmove.to_string();
            s += " ";
        }
        s
    }
}

const ZOBRIST_SIZE: usize = 960;

pub mod zobrist {
    use std::future::pending;

use crate::gce::board::types::*;


    static ZOBRIST: [u64; ZOBRIST_SIZE] = init_zobrist(); // 960 = 64*15
    /* The size is 960 = 64 * 15. So that piece index * 64 + square index will always yield valid index.
       This also leaves the first 64 places ununsed. Those can hence be used for the remaining date.
       That being side to move (0), 16 casling rights (1-16), file of en passant square (17-25)   */

    const fn prg(state: &mut u64) -> u64 { // first call should use 0xd9c4c8c90a947393
        *state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    const fn init_zobrist() -> [u64; ZOBRIST_SIZE] {
        let mut a = [0; ZOBRIST_SIZE];
        let mut state = 0xd9c4c8c90a947393;
        let mut i = 0;
        loop {
            if i == ZOBRIST_SIZE {
                break;
            }
            a[i] = prg(&mut state);
            i += 1;
        }
        a
    }

    fn key(sq: Square, piece: Piece) -> u64 {
        debug_assert!(
            (0 < piece.index() && piece.index() < 7)
        || (8 < piece.index() && piece.index() < 15)
        );
        //println!("ZOBRIST KEY; {}, {}", sq.to_string(), piece.to_string());
        ZOBRIST[(piece.index() << 6) | sq.index()]
    }

    pub fn add_piece(to_sq: Square, piece: Piece) -> u64 {
        key(to_sq, piece)
    }

    pub fn remove_piece(from_sq: Square, piece: Piece) -> u64 {
        key(from_sq, piece)
    }

    pub fn move_piece(from_sq: Square, to_sq: Square, piece: Piece) -> u64 {
        key(from_sq, piece) ^ key(to_sq, piece)
    }

    pub fn side_to_move() -> u64 {
        //println!("side_to_move");
        ZOBRIST[0]
    }

    pub fn white_kingside_castling() -> u64 {
        ZOBRIST[1 + CastlingRights::WhiteOO as usize]
    }

    pub fn white_queenside_castling() -> u64 {
        ZOBRIST[1 + CastlingRights::WhiteOOO as usize]
    }

    pub fn white_castling() -> u64 {
        ZOBRIST[1 + CastlingRights::WhiteCastling as usize]
    }

    pub fn black_kingside_castling() -> u64 {
        ZOBRIST[1 + CastlingRights::BlackOO as usize]
    }

    pub fn black_queenside_castling() -> u64 {
        ZOBRIST[1 + CastlingRights::BlackOOO as usize]
    }

    pub fn black_castling() -> u64 {
        ZOBRIST[1 + CastlingRights::BlackCastling as usize]
    }

    pub fn castling(rights: CastlingRights) -> u64 {
        //println!("castling, {:?}", rights);
        ZOBRIST[1 + rights as usize]
    }

    pub fn en_passant(file: File) -> u64 {
        //println!("en_passant");
        ZOBRIST[17 + file as usize]
    }
}

pub struct SearchContext<'a> {
    board: &'a mut Position,
    move_list: &'a mut [Move; MOVE_ARRAY_SIZE],
    index: &'a mut usize,
    max_depth: u8,
    searched_nodes: u32,
    stop_flag: Arc<AtomicBool>
}

impl<'a> SearchContext<'a> {
    pub fn create(board: &'a mut Position, move_list: &'a mut [Move; MOVE_ARRAY_SIZE], index: &'a mut usize, max_depth: u8, searched_nodes: u32, stop_flag: Arc<AtomicBool>) -> SearchContext<'a> {
        SearchContext{board, move_list, index, max_depth, searched_nodes, stop_flag}
    }

    pub fn visit_node(mut self) {
        self.searched_nodes += 1;
    }

    pub fn get_searched_nodes(self) -> u32 {
        self.searched_nodes
    }
}


