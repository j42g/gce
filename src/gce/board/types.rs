use std::{fmt::Formatter, sync::{Arc, atomic::AtomicBool}};

use crate::gce::{board::position::Position, eval::evaluator::Evaluator, moves::{move_generator::MoveGenerator}};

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

    pub const fn from_type_and_color(piecetype: PieceType, color: Color) -> Piece {
        Piece::from_u8(((color as u8) << 3) | (piecetype as u8))
    }

    #[inline(always)]
    pub const fn piecetype(self) -> PieceType {
        PieceType::from_u8((self as u8) & 0b111)
    }
    
    #[inline(always)]
    pub const fn color(self) -> Color {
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
            &_ => panic!("Invalid piece: {}", c)

        }
    }

    #[inline(always)]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline(always)]
    pub const fn from_u8(piece: u8) -> Piece {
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
            _ => { panic!("Invalid piece"); }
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
    pub const fn from_u8(piecetype: u8) -> PieceType {
        match piecetype {
            0 => PieceType::NoPieceType,
            1 => PieceType::Pawn,
            2 => PieceType::Knight,
            3 => PieceType::Bishop,
            4 => PieceType::Rook,
            5 => PieceType::Queen,
            6 => PieceType::King,
            _ => panic!("Invalid Piecetype")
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
            _ => panic!("Invalid Piecetype: {}", piece)
        }
    }

    pub const fn index(self) -> usize {
        self as usize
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
    pub const fn from_u8(color: u8) -> Color {
        match color {
            0 => Color::White,
            1 => Color::Black,
            _ => panic!("Invalid Color")
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn flip(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    pub fn from_string(s: String) -> Color {
        match s.as_str() {
            "w" => Color::White,
            "b" => Color::Black,
            _ => panic!("Invalid color: {}", s)
        }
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
    pub const fn from_u8(file: u8) -> File {
        match file {
            0 => File::AFile,
            1 => File::BFile,
            2 => File::CFile,
            3 => File::DFile,
            4 => File::EFile,
            5 => File::FFile,
            6 => File::GFile,
            7 => File::HFile,
            _ => panic!("Invalid file"),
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
            _ => panic!("Invalid file: {}", file),
        }
    }

    pub fn to_string(self) -> String {
        match self {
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

    pub const fn index(self) -> usize {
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
    pub const fn from_u8(rank: u8) -> Rank {
        match rank {
            0 => Rank::Rank1,
            1 => Rank::Rank2,
            2 => Rank::Rank3,
            3 => Rank::Rank4,
            4 => Rank::Rank5,
            5 => Rank::Rank6,
            6 => Rank::Rank7,
            7 => Rank::Rank8,
            _ => panic!("Invalid rank"),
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

    pub fn to_string(self) -> String {
        ((self as u8) + 1).to_string()
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square {
    sq: u8
}

// Encoded as numbers starting from A1 to H8. Note that NONE is needed for En Passant, but this should never index into the board of course.
impl Square {
    pub const NONE: Self = Square::from_u8(64);

    pub const A1: Self = Square::from_u8(0);
    pub const B1: Self = Square::from_u8(1);
    pub const C1: Self = Square::from_u8(2);
    pub const D1: Self = Square::from_u8(3);
    pub const E1: Self = Square::from_u8(4);
    pub const F1: Self = Square::from_u8(5);
    pub const G1: Self = Square::from_u8(6);
    pub const H1: Self = Square::from_u8(7);

    pub const A2: Self = Square::from_u8(8);
    pub const B2: Self = Square::from_u8(9);
    pub const C2: Self = Square::from_u8(10);
    pub const D2: Self = Square::from_u8(11);
    pub const E2: Self = Square::from_u8(12);
    pub const F2: Self = Square::from_u8(13);
    pub const G2: Self = Square::from_u8(14);
    pub const H2: Self = Square::from_u8(15);

    pub const A3: Self = Square::from_u8(16);
    pub const B3: Self = Square::from_u8(17);
    pub const C3: Self = Square::from_u8(18);
    pub const D3: Self = Square::from_u8(19);
    pub const E3: Self = Square::from_u8(20);
    pub const F3: Self = Square::from_u8(21);
    pub const G3: Self = Square::from_u8(22);
    pub const H3: Self = Square::from_u8(23);

    pub const A4: Self = Square::from_u8(24);
    pub const B4: Self = Square::from_u8(25);
    pub const C4: Self = Square::from_u8(26);
    pub const D4: Self = Square::from_u8(27);
    pub const E4: Self = Square::from_u8(28);
    pub const F4: Self = Square::from_u8(29);
    pub const G4: Self = Square::from_u8(30);
    pub const H4: Self = Square::from_u8(31);

    pub const A5: Self = Square::from_u8(32);
    pub const B5: Self = Square::from_u8(33);
    pub const C5: Self = Square::from_u8(34);
    pub const D5: Self = Square::from_u8(35);
    pub const E5: Self = Square::from_u8(36);
    pub const F5: Self = Square::from_u8(37);
    pub const G5: Self = Square::from_u8(38);
    pub const H5: Self = Square::from_u8(39);

    pub const A6: Self = Square::from_u8(40);
    pub const B6: Self = Square::from_u8(41);
    pub const C6: Self = Square::from_u8(42);
    pub const D6: Self = Square::from_u8(43);
    pub const E6: Self = Square::from_u8(44);
    pub const F6: Self = Square::from_u8(45);
    pub const G6: Self = Square::from_u8(46);
    pub const H6: Self = Square::from_u8(47);

    pub const A7: Self = Square::from_u8(48);
    pub const B7: Self = Square::from_u8(49);
    pub const C7: Self = Square::from_u8(50);
    pub const D7: Self = Square::from_u8(51);
    pub const E7: Self = Square::from_u8(52);
    pub const F7: Self = Square::from_u8(53);
    pub const G7: Self = Square::from_u8(54);
    pub const H7: Self = Square::from_u8(55);

    pub const A8: Self = Square::from_u8(56);
    pub const B8: Self = Square::from_u8(57);
    pub const C8: Self = Square::from_u8(58);
    pub const D8: Self = Square::from_u8(59);
    pub const E8: Self = Square::from_u8(60);
    pub const F8: Self = Square::from_u8(61);
    pub const G8: Self = Square::from_u8(62);
    pub const H8: Self = Square::from_u8(63);

    pub const fn from_u8(sq: u8) -> Square {
        Square { sq }
    }

    pub const fn to_u8(self) -> u8 {
        self.sq
    }

    pub const fn from_i8(sq_i8: i8) -> Square {
        let sq = sq_i8 as u8;
        Square { sq }
    }

    pub const fn to_i8(self) -> i8 {
        self.sq as i8
    }

    pub const fn index(self) -> usize {
        self.sq as usize
    }

    pub const fn get_file(self) -> File {
        File::from_u8(self.sq & 7) // acts as mod 8
    }

    pub const fn get_rank(self) -> Rank {
        Rank::from_u8(self.sq >> 3)
    }

    pub const fn get_file_rank(self) -> (File, Rank) {
        (File::from_u8(self.sq & 7), Rank::from_u8(self.sq >> 3))
    }

    pub const fn add(self, dir: Direction) -> Square {
        Square::from_u8((self.sq as i8 + dir as i8) as u8)
    }

    pub const fn sub(self, dir: Direction) -> Square {
        Square::from_u8((self.sq as i8 - dir as i8) as u8)
    }

    pub fn from_string(sq: String) -> Square { // sq soll sowas wie e3 sein, also "file""rank"
        let file = File::from_string(sq.chars().nth(0).unwrap().to_string());
        let rank = Rank::from_string(sq.chars().nth(1).unwrap().to_string());
        let sq = (file as u8) + ((rank as u8) << 3);
        Square { sq }
    }

    pub fn to_string(self) -> String {
        self.get_file().to_string() + &self.get_rank().to_string()
    }
}

// A move is encoded as
// 0b00000000 00000000
// [2 bits of movetype][2 bits for promotion piece][6bits of from_sq][6 bits of to_sq]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move(u16);
pub const MOVE_ARRAY_SIZE: usize = 4096;

impl Move {

    pub const NONE: Move = Move(0);

    pub const WHITE_KINGSIDE_CASTLE:  Move = Move((MoveType::Castling as u16) | ((Square::E1.sq as u16) << 6) | (Square::G1.sq as u16));
    pub const WHITE_QUEENSIDE_CASTLE: Move = Move((MoveType::Castling as u16) | ((Square::E1.sq as u16) << 6) | (Square::C1.sq as u16));
    pub const BLACK_KINGSIDE_CASTLE:  Move = Move((MoveType::Castling as u16) | ((Square::E8.sq as u16) << 6) | (Square::G8.sq as u16));
    pub const BLACK_QUEENSIDE_CASTLE: Move = Move((MoveType::Castling as u16) | ((Square::E8.sq as u16) << 6) | (Square::C8.sq as u16));

    pub fn from_string(board: &mut Position, move_string: String) -> Move {
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
        let mut index = 0;
        let mut move_generator = MoveGenerator::new();
        move_generator.generate_legal_moves(board, &mut move_list, &mut index);
        for i in 0..index {
            if move_list[i].to_string() == move_string {
                return move_list[i];
            }
        }
        Move::NONE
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

    #[inline(always)]
    pub fn make_move(from_sq: Square, to_sq: Square) -> Move {
        Move( ((from_sq.sq as u16) << 6) | (to_sq.sq as u16) )
    }

    #[inline(always)]
    pub fn make_move_promotion(from_sq: Square, to_sq: Square, piecetype: PieceType) -> Move {
        Move( (MoveType::Promotion as u16) | ((piecetype as u16 - 2) << 12) | ((from_sq.sq as u16) << 6) | (to_sq.sq as u16) )
    }

    #[inline(always)]
    pub fn make_move_enpassant(from_sq: Square, to_sq: Square) -> Move {
        Move( (MoveType::EnPassant as u16) | ((from_sq.sq as u16) << 6) | (to_sq.sq as u16) )
    }

    #[inline(always)]
    pub fn make_move_castling(from_sq: Square, to_sq: Square) -> Move {
        Move( (MoveType::Castling as u16) | ((from_sq.sq as u16) << 6) | (to_sq.sq as u16) )
    }

    #[inline(always)]
    pub fn get_promotion_piece(self) -> PieceType {
        PieceType::from_u8((((self.0 >> 12) & 0b11) + 2) as u8)
    }

    #[inline(always)]
    pub fn from_sq(self) -> Square {
        let sq = ((self.0 >> 6) & 0x3F) as u8;
        Square { sq }
    }

    #[inline(always)]
    pub fn to_sq(self) -> Square {
        let sq = (self.0 & 0x3F) as u8;
        Square { sq }
    }

    #[inline(always)]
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

    #[inline(always)]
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
    pub const DIRECTIONS_KNIGHT: [Direction; 8] = [Direction::NorthNorthEast, Direction::NorthNorthWest,
                                               Direction::WestNorthWest, Direction::WestSouthWest,
                                               Direction::SouthSouthWest, Direction::SouthSouthEast,
                                               Direction::EastSouthEast, Direction::EastNorthEast];

    pub const DIRECTIONS_BISHOP: [Direction; 4] = [Direction::NorthEast, Direction::SouthEast, Direction::SouthWest, Direction::NorthWest];
    pub const DIRECTIONS_ROOK: [Direction; 4] = [Direction::North, Direction::East, Direction::South, Direction::West];
    pub const DIRECTIONS_QUEEN: [Direction; 8] = [Direction::NorthEast, Direction::SouthEast, Direction::SouthWest, Direction::NorthWest,
                                                  Direction::North, Direction::East, Direction::South, Direction::West];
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
    pub const fn from_u8(cr: u8) -> CastlingRights {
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
            _ => panic!("Invalid castlingright")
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

    pub const fn and(self, rhs: Self) -> Self {
        CastlingRights::from_u8(self as u8 & rhs as u8)
    }

    pub const fn of_color(self, color: Color) -> CastlingRights {
        match color {
            Color::White => self.and(CastlingRights::WhiteCastling),
            Color::Black => self.and(CastlingRights::BlackCastling),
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
pub struct UndoMoveInfo(CastlingRights, Square, Move, Piece, u8, bool, bool, Evaluator);

impl UndoMoveInfo {
    pub fn create(castling_rights_before: CastlingRights, enpassant_before: Square, cmove: Move, captured_piece: Piece, fifty_move_rule: u8, in_check: bool, hashed_ep: bool, eval: Evaluator) -> UndoMoveInfo {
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

    pub fn get_eval(self) -> Evaluator {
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
pub struct VariationEval {
    variation: Vec<Move>,
    eval: i32,
}

pub const VARIATION_EVAL_NONE: VariationEval = VariationEval::new(Vec::new(), 0);

impl VariationEval {
    pub const fn new(variation: Vec<Move>, eval: i32) -> VariationEval {
        VariationEval { variation, eval }
    }

    pub fn get_eval(&self) -> i32 {
        self.eval
    }

    pub fn flip(&mut self) {
        self.eval = -self.eval;
    }

    pub fn prepend_move(&mut self, cmove: Move) {
        self.variation.insert(0, cmove);
    }

    pub fn get_first_move(&self) -> Option<Move> {
        self.variation.first().copied()
    }

    pub fn to_string(&self) -> String {
        let mut s = format!("Eval: {}, ", self.eval);
        for cmove in &self.variation {
            s += &cmove.to_string();
            s += " ";
        }
        s
    }
}

const ZOBRIST_SIZE: usize = 960;

pub mod zobrist {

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BitBoard {
    bb: u64
}

impl BitBoard {
    pub(crate) const ZERO: BitBoard = BitBoard::new(0);
    pub(crate) const ONE: BitBoard = BitBoard::new(1);

    pub const fn new(bb: u64) -> BitBoard {
        BitBoard { bb }
    }

    pub const fn get_bb(self) -> u64 {
        self.bb
    }

    pub const fn from_sq(sq: Square) -> BitBoard {
        let bb = 1 << sq.to_u8();
        BitBoard { bb }
    }

    pub const fn lsb(self) -> Square {
        debug_assert!(self.bb != 0);

        Square::from_u8(self.bb.trailing_zeros() as u8)
    }

    pub const fn pop_lsb(&mut self) -> Square {
        debug_assert!(self.bb != 0);

        let sq = self.lsb();
        self.bb &= self.bb - 1;
        sq
    }

    pub const fn lsb_bb(self) -> BitBoard {
        debug_assert!(self.bb != 0);

        let bb = self.bb.isolate_lowest_one();
        BitBoard { bb }
    }

    pub const fn pop_lsb_bb(&mut self) -> BitBoard {
        debug_assert!(self.bb != 0);

        let sq = self.lsb_bb();
        self.bb &= self.bb - 1;
        sq
    }

    pub const fn count_ones(self) -> u32 {
        self.bb.count_ones()
    }

    pub const fn reverse_bits(self) -> BitBoard {
        let bb = self.bb.reverse_bits();
        BitBoard { bb }
    }

    pub const fn reverse_single_bit(self) -> BitBoard {
        debug_assert!(self.bb.count_ones() == 1);
        
        let bb = 1u64 << (63 - self.lsb().index());
        BitBoard { bb }
    }

    pub const fn swap_bytes(self) -> BitBoard {
        let bb = self.bb.swap_bytes();
        BitBoard { bb }
    }

    pub const fn wrapping_sub(self, rhs: BitBoard) -> BitBoard {
        let bb = self.bb.wrapping_sub(rhs.bb);
        BitBoard { bb }
    }
}

// consts for bitboards
impl BitBoard {
    pub const fn bitand_c(self, rhs: Self) -> Self {
        let bb = self.bb & rhs.bb;
        BitBoard { bb }
    }

    pub const fn bitand_assign_c(&mut self, rhs: Self) {
        self.bb &= rhs.bb
    }

    pub const fn bitor_c(self, rhs: Self) -> Self {
        let bb = self.bb | rhs.bb;
        BitBoard { bb }
    }

    pub const fn bitor_assign_c(&mut self, rhs: Self) {
        self.bb |= rhs.bb
    }

    pub const fn bitxor_c(self, rhs: Self) -> Self {
        let bb = self.bb ^ rhs.bb;
        BitBoard { bb }
    }

    pub const fn bitxor_assign_c(&mut self, rhs: Self) {
        self.bb ^= rhs.bb
    }

    pub const fn not_c(self) -> Self {
        let bb = !self.bb;
        BitBoard {bb}
    }

    pub const fn shl_c(self, rhs: usize) -> Self {
        let bb = self.bb << rhs;
        BitBoard {bb}
    }

    pub const fn shr_c(self, rhs: usize) -> Self {
        let bb = self.bb >> rhs;
        BitBoard {bb}
    }

    pub const fn unbounded_shl_c(self, rhs: usize) -> Self {
        let bb = self.bb.unbounded_shl(rhs as u32);
        BitBoard {bb}
    }

    pub const fn unbounded_shr_c(self, rhs: usize) -> Self {
        let bb = self.bb.unbounded_shr(rhs as u32);
        BitBoard {bb}
    }
}

impl std::ops::BitAnd for BitBoard {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        let bb = self.bb & rhs.bb;
        BitBoard {bb}
    }
}

impl std::ops::BitAndAssign for BitBoard {
    fn bitand_assign(&mut self, rhs: Self)  {
        self.bb &= rhs.bb;
    }
}

impl std::ops::BitOr for BitBoard {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        let bb = self.bb | rhs.bb;
        BitBoard {bb}
    }
}

impl std::ops::BitOrAssign for BitBoard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.bb |= rhs.bb
    }
}

impl std::ops::BitXor for BitBoard {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self::Output {
        let bb = self.bb ^ rhs.bb;
        BitBoard {bb}
    }
}

impl std::ops::BitXorAssign for BitBoard {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.bb ^= rhs.bb
    }
}

impl std::ops::Not for BitBoard {
    type Output = Self;
    fn not(self) -> Self::Output {
        let bb = !self.bb;
        BitBoard {bb}
    }
}

impl std::ops::Shl for BitBoard {
    type Output = Self;
    fn shl(self, rhs: BitBoard) -> Self::Output {
        let bb = self.bb << rhs.bb;
        BitBoard {bb}
    }
}

impl std::ops::Shr for BitBoard {
    type Output = Self;
    fn shr(self, rhs: BitBoard) -> Self::Output {
        let bb = self.bb >> rhs.bb;
        BitBoard {bb}
    }
}

impl std::ops::Add for BitBoard {
    type Output = BitBoard;

    fn add(self, rhs: Self) -> Self {
        let bb = self.bb + rhs.bb;
        BitBoard { bb }
    }
}

impl std::ops::Sub for BitBoard {
    type Output = BitBoard;

    fn sub(self, rhs: Self) -> Self {
        let bb = self.bb - rhs.bb;
        BitBoard { bb }
    }
}

impl std::fmt::Display for BitBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "\n")?;
        for rank in (0..8).rev() {
            write!(f, "{}| ", rank)?;
            for file in 0..8 {
                let bit = (self.bb >> (file + (rank << 3))) & 1;
                write!(f, "{} ", bit)?;
            }
            write!(f, "\n")?;
        }
        write!(f, "   ---------------\n")?;
        write!(f, "   ")?;
        for c in "abcdefgh".chars() {
            write!(f, "{} ", c)?;
        }
        write!(f, "\n")?;
        Ok(())
    }
}

pub const TT_SIZE_MB: usize = 16;
pub const TT_SIZE: usize = {
    let entry_size = std::mem::size_of::<TTEntry>();
    let a = (TT_SIZE_MB * 1024*1024 / entry_size);
    a.isolate_highest_one()
};
pub const TT_MASK: usize = TT_SIZE - 1;
pub struct TranspositionTable {
    table: Vec<TTEntry>
}

impl TranspositionTable {
    pub fn new() -> TranspositionTable {
        let table = vec![TTEntry::NONE; TT_SIZE];
        TranspositionTable { table }
    }
}

impl std::ops::Index<u64> for TranspositionTable {
    type Output = TTEntry;

    fn index(&self, hash: u64) -> &Self::Output {
        &self.table[(hash as usize) & TT_MASK]
    }
}

impl std::ops::IndexMut<u64> for TranspositionTable {

    fn index_mut(&mut self, hash: u64) -> &mut Self::Output {
        &mut self.table[(hash as usize) & TT_MASK]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TTEntry {
    hash: u64,
    searched_depth: u8,
    best: Move,
    eval: i32,
    nodetype: NodeType
}

impl TTEntry {
    pub const NONE: TTEntry = TTEntry::new(0, 0, Move::NONE, 0, NodeType::Exact);

    pub const fn new(hash: u64, searched_depth: u8, best: Move, eval: i32, nodetype: NodeType) -> TTEntry {
        TTEntry { hash, searched_depth, best, eval, nodetype }
    }

    pub const fn get_hash(self) -> u64 {
        self.hash
    }

    pub const fn get_searched_depth(self) -> u8 {
        self.searched_depth
    }

    pub const fn get_best(self) -> Move {
        self.best
    }

    pub const fn get_eval(self) -> i32 {
        self.eval
    }

    pub const fn get_nodetype(self) -> NodeType {
        self.nodetype
    }
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NodeType {
    Exact,
    UpperBound,
    LowerBound
}

#[derive(Debug)]
pub struct History {
    history: [[[i16; 64]; 64]; 2],
}

impl History {

    pub const MAX: i16 = 16384;
    pub const MIN: i16 = -History::MAX;

    pub fn new() -> History {
        let history = [[[0; 64]; 64]; 2];
        History { history }
    }

    #[inline(always)]
    pub fn update(&mut self, color: Color, from_sq: Square, to_sq: Square, bonus: i16) {
        let clamped_bonus = bonus.clamp(History::MIN, History::MAX);
        let color_idx = color.index();
        let from_idx = from_sq.index();
        let to_idx = to_sq.index();

        let result = clamped_bonus as i64 - (self.history[color_idx][from_idx][to_idx] as i64 * clamped_bonus.abs() as i64) / (History::MAX as i64);

        self.history[color_idx][from_idx][to_idx] += result as i16;
    }

    #[inline(always)]
    pub fn get(&self, color: Color, from_sq: Square, to_sq: Square) -> i16 {
        self.history[color.index()][from_sq.index()][to_sq.index()]
    }
}
