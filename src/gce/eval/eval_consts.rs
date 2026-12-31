pub const BISHOP_PAIR_BONUS: i32 = 50;
pub const SIDED_BISHOP_PAIR_BONUS: [i32; 2] = [BISHOP_PAIR_BONUS, -BISHOP_PAIR_BONUS];
pub const ROOK_ON_OPEN_FILE_BONUS: i32 = 40;
pub const ISOLATED_PAWN_PENALITY: i32 = -30;
pub const DOUBLE_PAWN_PENALITY: i32 = -40;
pub const TRIPLED_PAWN_PENALITY: i32 = -80;
pub const PASSED_PAWN_BONUS: i32 = 100;
pub const PAWN_AROUND_KING: i32 = 20;
pub const PIECE_EVAL: [i32; 16] = [0, 100, 325, 325, 500, 975, 2000, 0, 0, -100, -325, -325, -500, -975, -2000, 0];
pub const PIECE_EVAL_UNBAISED: [i32; 16] = [0, 100, 325, 325, 500, 975, 2000, 0, 0, 100, 325, 325, 500, 975, 2000, 0];  // king is 2k on purpose
pub const POSITIONAL_VALUES: [[i32; 64]; 16] = [[0; 64], WHITE_PAWN_POS_VALUES, WHITE_KNIGHT_POS_VALUES, WHITE_BISHOP_POS_VALUES, WHITE_ROOK_POS_VALUES, WHITE_QUEEN_POS_VALUES, WHITE_KING_POS_VALUES, [0; 64],
                                                [0; 64], BLACK_PAWN_POS_VALUES, BLACK_KNIGHT_POS_VALUES, BLACK_BISHOP_POS_VALUES, BLACK_ROOK_POS_VALUES, BLACK_QUEEN_POS_VALUES, BLACK_KING_POS_VALUES, [0; 64]];

pub const ENGAME_WEIGHTS: [i32; 16] = [0, 0, 1, 1, 2, 4, 0, 0, 0, 0, 1, 1, 2, 4, 0, 0];

pub const PAWN_ENDGAME_POS_VALUE: [[i32; 64]; 2] = [WHITE_PAWN_ENDGAME_POS_VALUE, BLACK_PAWN_ENDGAME_POS_VALUE];
pub const KING_ENDGAME_POS_VALUE: [[i32; 64]; 2] = [WHITE_KING_ENDGAME_POS_VALUE, BLACK_KING_ENDGAME_POS_VALUE];


pub const WHITE_PAWN_POS_VALUES: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    20, 20, 10, -10, -10, 10, 20, 20,
    0, -20, 20, 15, 15, 11, -10, 0,
    -10, -20, 24, 33, 33, 12, -10, -10,
    15, 15, 15, 30, 30, 15, 15, 15,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

pub const WHITE_KNIGHT_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0,
    2, 10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 25, 25, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 30, 30, 30, 30, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0, 
];

pub const WHITE_BISHOP_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0,
    2, 10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0,
];

pub const WHITE_ROOK_POS_VALUES: [i32; 64] = [
    0,  5, 20, 20, 20, 20,  5, 0,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    5, 10, 10, 10, 10, 10, 10, 5,
    20, 40, 40, 40, 40, 40, 40, 20,
    0, 5, 5, 5, 5, 5, 5, 0,
];

pub const WHITE_QUEEN_POS_VALUES: [i32; 64] = [
    0, 2, 8, 8, 8, 8, 2, 0, 2,
    10, 12, 14, 14, 12, 10, 2,
    8, 12, 20, 20, 20, 20, 12, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 14, 20, 30, 30, 20, 14, 8,
    8, 12, 20, 20, 20, 20, 12, 8,
    2, 10, 12, 14, 14, 12, 10, 2,
    0, 2, 8, 8, 8, 8, 2, 0,
];

pub const WHITE_KING_POS_VALUES: [i32; 64] = [
    25, 40, 20, 0, 0, 20, 40, 25,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, -5, -5, -5, -5, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0
];

pub const WHITE_PAWN_ENDGAME_POS_VALUE: [i32; 64] = [ 0,  0,  0,  0,  0,  0,  0,  0, 
15, 10, 10, 10, 10, 10, 10, 15, 
25, 20, 20, 20, 20, 20, 20, 25, 
45, 40, 40, 40, 40, 40, 40, 45, 
55, 50, 50, 50, 50, 50, 50, 55, 
75, 70, 70, 70, 70, 70, 70, 75, 
150, 100, 100, 100, 100, 100, 100, 150, 
 0,  0,  0,  0,  0,  0,  0,  0];

pub const WHITE_KING_ENDGAME_POS_VALUE: [i32; 64] = [
-150, -120, -110, -100, -100, -110, -120, -150,
-120, -75, -37, -37, -37, -37, -75, -120,
-110, -37, 50, 50, 50, 50, -37, -110,
-100, -20, 50, 100, 100, 50, -20, -100,
-100, -10, 50, 100, 100, 50, -10, -100,
-110, -5, 50, 50, 50, 50, -5, -110,
-120, 0, 10, 10, 10, 10, 0, -120,
-150, -120, -110, -100, -100, -110, -120, -150


 ];

pub const BLACK_PAWN_POS_VALUES: [i32; 64] = [ 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
-15, -15, -15, -30, -30, -15, -15, -15, 
20, 20, -12, -30, -30, -12, 20, 20, 
20, 20, -11, -15, -15, -11, 20, 20, 
-20, -20, -10, 10, 10, -10, -20, -20, 
 0,  0,  0,  0,  0,  0,  0,  0];

pub const BLACK_KNIGHT_POS_VALUES: [i32; 64] = [ 0, -2, -8, -8, -8, -8, -2,  0, 
-2, -10, -12, -14, -14, -12, -10, -2, 
-8, -12, -30, -30, -30, -30, -12, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -14, -20, -25, -25, -20, -14, -8, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-2, -10, -12, -14, -14, -12, -10, -2, 
 0, -2, -8, -8, -8, -8, -2,  0];

pub const BLACK_BISHOP_POS_VALUES: [i32; 64] = [ 0, -2, -8, -8, -8, -8, -2,  0, 
-2, -10, -12, -14, -14, -12, -10, -2, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-2, -10, -12, -14, -14, -12, -10, -2, 
 0, -2, -8, -8, -8, -8, -2,  0];

pub const BLACK_ROOK_POS_VALUES: [i32; 64] = [ 0, -5, -5, -5, -5, -5, -5,  0, 
-20, -40, -40, -40, -40, -40, -40, -20, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
-5, -10, -10, -10, -10, -10, -10, -5, 
 0, -5, -20, -20, -20, -20, -5,  0];

pub const BLACK_QUEEN_POS_VALUES: [i32; 64] = [ 0, -2, -8, -8, -8, -8, -2,  0, 
-2, -10, -12, -14, -14, -12, -10, -2, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -14, -20, -30, -30, -20, -14, -8, 
-8, -12, -20, -20, -20, -20, -12, -8, 
-2, -10, -12, -14, -14, -12, -10, -2, 
 0, -2, -8, -8, -8, -8, -2,  0];

pub const BLACK_KING_POS_VALUES: [i32; 64] = [ 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  5,  5,  5,  5,  0,  0, 
 0,  0,  0,  0,  0,  0,  0,  0, 
-25, -40, -20,  0,  0, -20, -40, -25];

pub const BLACK_PAWN_ENDGAME_POS_VALUE: [i32; 64] = [ 0,  0,  0,  0,  0,  0,  0,  0, 
-150, -100, -100, -100, -100, -100, -100, -150, 
-75, -70, -70, -70, -70, -70, -70, -75, 
-55, -50, -50, -50, -50, -50, -50, -55, 
-45, -40, -40, -40, -40, -40, -40, -45, 
-25, -20, -20, -20, -20, -20, -20, -25, 
-15, -10, -10, -10, -10, -10, -10, -15, 
 0,  0,  0,  0,  0,  0,  0,  0];

pub const BLACK_KING_ENDGAME_POS_VALUE: [i32; 64] = [
150, 120, 110, 100, 100, 110, 120, 150, 
120,  0, -10, -10, -10, -10,  0, 120, 
110,  5, -50, -50, -50, -50,  5, 110, 
100, 10, -50, -100, -100, -50, 10, 100, 
100, 20, -50, -100, -100, -50, 20, 100, 
110, 37, -50, -50, -50, -50, 37, 110, 
120, 75, 37, 37, 37, 37, 75, 120, 
150, 120, 110, 100, 100, 110, 120, 150];


#[test]
pub fn flip() {
    print!("pub const BLACK_PAWN_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_PAWN_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_PAWN_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KNIGHT_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_KNIGHT_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_KNIGHT_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_BISHOP_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_BISHOP_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_BISHOP_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_ROOK_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_ROOK_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_ROOK_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_QUEEN_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_QUEEN_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_QUEEN_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KING_POS_VALUES: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_KING_POS_VALUES[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_KING_POS_VALUES[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_PAWN_ENDGAME_POS_VALUE: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_PAWN_ENDGAME_POS_VALUE[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_PAWN_ENDGAME_POS_VALUE[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KING_ENDGAME_POS_VALUE: [i32; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}, ", -WHITE_KING_ENDGAME_POS_VALUE[i ^ 56]);
        } else {
            print!("{:2}];", -WHITE_KING_ENDGAME_POS_VALUE[i ^ 56]);
        }
    }
    println!("\n");

    
}
