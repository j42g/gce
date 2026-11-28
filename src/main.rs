extern crate core;


use crate::gce::board::types::*;
use crate::gce::board::normal_board::*;
use crate::gce::moves::move_generation::*;

mod gce {
    pub(crate) mod board {
        pub(crate) mod normal_board;
        pub(crate) mod types;
        pub(crate) mod bitboard;
    }
    pub(crate) mod moves{
        pub(crate) mod move_generation;
    }

    pub(crate) mod eval {
        pub(crate) mod simple_eval;
    }

    pub(crate) mod searching {
        pub(crate) mod search;
    }
}


fn main() { // rnbqkbnr/pppppppp/8/4b3/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1
    let a = NormalBoard::from_fen("rnbqkbnr/1ppppppp/p7/8/8/PP6/2PPPPPP/RNBQKBNR b KQkq - 3 2");
    println!("{}", a.to_fen());
    let mut movelist: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    let mut index: usize = 0;
    generate_all_moves(&a, &mut movelist, &mut index);
    for i in 0..index {
        println!("{}", Move::to_string(movelist[i]));
    }
    println!("{}", a.to_fen());

}
