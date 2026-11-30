extern crate core;


use std::io;
use std::io::Write;
use std::io::stdout;
use std::thread;

use crate::gce::board::types::*;
use crate::gce::board::normal_board::*;
use crate::gce::moves::move_generation::*;
use crate::gce::searching::search::*;
use crate::gce::eval::simple_eval::*;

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
    // console_game();
    /*let mut board = NormalBoard::from_fen("rn1q2k1/ppnb2p1/7p/4rp1P/1P2N3/5P2/P2P2P1/R3KB1R w KQ - 0 19");
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    let mut index: usize = 0;
    let mut res = search(&mut board, &mut move_list, &mut index, 4);*/
    /*res.sort_by(|T, S| T.get_eval().cmp(&S.get_eval()));
    for move_eval in res {
        println!("Move: {}, Eval: {}", move_eval.get_cmove().to_string(), move_eval.get_eval());
    }
    for i in 0..index {
        println!("{}", Move::to_string(move_list[i]));
    }
    println!("{}", board.to_fen());*/
    /*let mut board = NormalBoard::from_fen("6k1/5ppp/8/8/8/1rrrr3/8/R5K1 w - - 0 1");
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    let mut index: usize = 0;
    let res = negamax_search_iterative_deepening(&mut board, &mut move_list, &mut index);
    println!("{}", res.to_string());*/
    uci();
    //play_against_itself();
}


pub fn console_game() {
    /*let mut board = NormalBoard::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    loop {
        let mut index: usize = 0;
        let mut res = search(&mut board, &mut move_list, &mut index, 5);
        res.sort_by(|T, S| T.get_eval().cmp(&S.get_eval()));
        /*for move_eval in res {
            println!("Move: {}, Eval: {}", move_eval.get_cmove().to_string(), move_eval.get_eval());
        }*/
        let mut engine_move = *res.last().unwrap();
        board.do_move(engine_move.get_cmove());
        println!("Played: {}, Eval: {}", engine_move.get_cmove().to_string(), engine_move.get_eval());
        let mut cmove_string = String::new();
        io::stdin()
            .read_line(&mut cmove_string)
            .expect("Failed to read line");
        let cmove = Move::from_string(cmove_string.trim().to_string());
        println!("Read move: {}", cmove.to_string());
        board.do_move(cmove);
    }*/
}

pub fn play_against_itself() {
    let mut board: NormalBoard = NormalBoard::new();
    let time = 10000;
    let mut index = 0;
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    loop {
        let result = negamax_search_iterative_deepening(&mut board, &mut move_list, &mut index, time);
        if let Some(cmove) = result.get_first_move() {
            board.do_move(*cmove);
            println!("{}", cmove.to_string());
        } else {
            board = NormalBoard::new();
            index = 0;
        }
    }
    
}

pub fn uci() {
    let mut board: NormalBoard = NormalBoard::new();
    let mut input: String = String::new();
    loop {
        input.clear();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let mut commands = input.trim().split_whitespace();
        match commands.next().unwrap() {
            "uci" => {
                println!("id name gce");
                println!("id author j42g");
                //println!("option");
                println!("uciok");
            }
            "debug" => {

            }
            "isready" => {
                println!("readyok");
            }
            "ucinewgame" => {
                
            }
            "position" => {
                match commands.next().unwrap() {
                    "fen" => {
                        let mut fen_str = String::new();
                        for i in 0..5 {
                            fen_str += commands.next().unwrap();
                            fen_str += " "
                        }
                        fen_str += commands.next().unwrap();
                        //println!("{}", fen_str);
                        board = NormalBoard::from_fen(&fen_str);
                    }
                    "startpos" => {
                        board = NormalBoard::new();
                        if commands.next() == Some("moves") {
                            commands.for_each(|m| {
                                let cmove = Move::from_string(&mut board, m.to_string());
                                board.do_move(cmove);
                                // println!("{}", board.to_fen());
                            });
                        }
                    }
                    _ => panic!("Invalid ")
                }
            }
            "go" => {
                let mut white_ms = 60000;
                let mut black_ms = 60000;
                if let Some(wtime) = commands.next()  {
                    if wtime == "wtime" {
                        white_ms = commands.next().unwrap().parse().unwrap();
                        if let Some(wtime) = commands.next()  {
                            if wtime == "btime" {
                                black_ms = commands.next().unwrap().parse().unwrap();
                            }
                        }
                    }
                }
                let mut index = 0;
                let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
                let mut nboard = board.clone();
                let time = if board.side_to_move() == Color::White {white_ms} else {black_ms};
                let handle = thread::spawn(move || {
                    let result = negamax_search_iterative_deepening(&mut nboard, &mut move_list, &mut index, time);
                    println!("bestmove {}", result.get_first_move().unwrap().to_string());
                    stdout().flush()
                });

            }
            "quit" => {
                // shut down 
                break;
            }

            _ => panic!()
        }
    }
}
