pub const BISHOP_PAIR_BONUS: i32 = 50;
pub const ROOK_ON_OPEN_FILE_BONUS: i32 = 40;
pub const ISOLATED_PAWN_PENALITY: i32 = -30;
pub const DOUBLE_PAWN_PENALITY: i32 = -40;
pub const TRIPLED_PAWN_PENALITY: i32 = -80;
pub const PASSED_PAWN_BONUS: i32 = 100;
pub const PAWN_INFRONT_OF_KING: i32 = 20;

pub const PIECE_EVAL: [i32; 16] = [0, 100, 325, 325, 500, 975, 2000, 0, 0, -100, -325, -325, -500, -975, -2000, 0];
pub const PIECE_EVAL_UNBAISED: [i32; 16] = [0, 100, 325, 325, 500, 975, 2000, 0, 0, 100, 325, 325, 500, 975, 2000, 0];  // king is 2k on purpose
pub const POSITIONAL_VALUES: [[i32; 64]; 16] = [[0; 64], WHITE_PAWN_POS_VALUES, WHITE_KNIGHT_POS_VALUES, WHITE_BISHOP_POS_VALUES, WHITE_ROOK_POS_VALUES, WHITE_QUEEN_POS_VALUES, WHITE_KING_POS_VALUES, [0; 64],
                                                [0; 64], BLACK_PAWN_POS_VALUES, BLACK_KNIGHT_POS_VALUES, BLACK_BISHOP_POS_VALUES, BLACK_ROOK_POS_VALUES, BLACK_QUEEN_POS_VALUES, BLACK_KING_POS_VALUES, [0; 64]];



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

pub const WHITE_PAWN_ENDGAME_POS_VALUE: [f64; 64] = [ 0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64, 
10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 
20f64, 20f64, 20f64, 20f64, 20f64, 20f64, 20f64, 20f64, 
40f64, 40f64, 40f64, 40f64, 40f64, 40f64, 40f64, 40f64, 
50f64, 50f64, 50f64, 50f64, 50f64, 50f64, 50f64, 50f64, 
70f64, 70f64, 70f64, 70f64, 70f64, 70f64, 70f64, 70f64, 
100f64, 100f64, 100f64, 100f64, 100f64, 100f64, 100f64, 100f64, 
 0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64,  0f64];

pub const WHITE_KING_ENDGAME_POS_VALUE: [f64; 64] = [
-15f64, -10f64, -10f64,-10f64, -10f64, -10f64, -10f64,-15f64, 
-10f64,  -7f64, -3f64,  -3f64,  -3f64, -3f64,  -7f64, -10f64, 
-10f64,  -3f64,  0f64,   2f64,   2f64,  0f64,  -3f64, -10f64, 
-10f64,  -3f64,  2f64,   6f64,   6f64,  2f64,  -3f64, -10f64, 
-10f64,  -3f64,  2f64,   6f64,   6f64,  2f64,  -3f64, -10f64, 
-10f64,  -3f64,  0f64,   2f64,   2f64,  0f64,  -3f64, -10f64, 
-10f64,  -7f64, -3f64,  -3f64,  -3f64, -3f64,  -7f64, -10f64,
-15f64, -10f64,-10f64,- 10f64, -10f64, -10f64, -10f64,-15f64];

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

pub const BLACK_PAWN_ENDGAME_POS_VALUE: [f64; 64] = [-0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64, 
-100f64, -100f64, -100f64, -100f64, -100f64, -100f64, -100f64, -100f64, 
-70f64, -70f64, -70f64, -70f64, -70f64, -70f64, -70f64, -70f64, 
-50f64, -50f64, -50f64, -50f64, -50f64, -50f64, -50f64, -50f64, 
-40f64, -40f64, -40f64, -40f64, -40f64, -40f64, -40f64, -40f64, 
-20f64, -20f64, -20f64, -20f64, -20f64, -20f64, -20f64, -20f64, 
-10f64, -10f64, -10f64, -10f64, -10f64, -10f64, -10f64, -10f64, 
-0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64, -0f64];

pub const BLACK_KING_ENDGAME_POS_VALUE: [f64; 64] = [15f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 15f64, 
10f64,  7f64,  3f64,  3f64,  3f64,  3f64,  7f64, 10f64, 
10f64,  3f64, -0f64, -2f64, -2f64, -0f64,  3f64, 10f64, 
10f64,  3f64, -2f64, -6f64, -6f64, -2f64,  3f64, 10f64, 
10f64,  3f64, -2f64, -6f64, -6f64, -2f64,  3f64, 10f64, 
10f64,  3f64, -0f64, -2f64, -2f64, -0f64,  3f64, 10f64, 
10f64,  7f64,  3f64,  3f64,  3f64,  3f64,  7f64, 10f64, 
15f64, 10f64, 10f64, 10f64, 10f64, 10f64, 10f64, 15f64];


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
    print!("pub const BLACK_PAWN_ENDGAME_POS_VALUE: [f64; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}f64, ", -WHITE_PAWN_ENDGAME_POS_VALUE[i ^ 56]);
        } else {
            print!("{:2}f64];", -WHITE_PAWN_ENDGAME_POS_VALUE[i ^ 56]);
        }
    }
    println!("\n");
    print!("pub const BLACK_KING_ENDGAME_POS_VALUE: [f64; 64] = [");
    for i in 0..64 {
        if i % 8 == 0 && i != 0 {
            println!("")
        }
        if i != 63 {
            print!("{:2}f64, ", -WHITE_KING_ENDGAME_POS_VALUE[i ^ 56]);
        } else {
            print!("{:2}f64];", -WHITE_KING_ENDGAME_POS_VALUE[i ^ 56]);
        }
    }
    println!("\n");

    
}
