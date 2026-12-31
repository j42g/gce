extern crate core;


use std::io;
use std::io::Write;
use std::io::stdout;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use crate::gce::board::types::*;
use crate::gce::board::position::*;
use crate::gce::searching::searcher::Searcher;

mod gce {
    pub(crate) mod board {
        pub(crate) mod position;
        pub(crate) mod types;
    }
    pub(crate) mod moves{
        pub(crate) mod move_generator;
        pub(crate) mod attacks;
    }

    pub(crate) mod eval {
        pub(crate) mod eval_consts;
        pub(crate) mod evaluator;
    }

    pub(crate) mod searching {
        pub(crate) mod searcher;
    }
}

fn main() { // rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
    //flip();
    //make_ai_data();
    //eval();
    uci();
}

fn eval() {
    //let mut board = Position::from_fen("4nr2/p3P1kp/1p4p1/2p2p2/5P2/8/PP4PP/3R2K1 b - - 0 34"); // no idea
    //let mut board = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"); // startpos
    //let mut board = Position::from_fen("r2qr1k1/5pp1/1b5p/8/2Q5/4B2P/5PP1/R3R1K1 w - - 0 23"); // open with many sliding pieces
    let mut board = Position::from_fen("6R1/8/8/4k3/8/8/8/6K1 b - - 0 8");
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
    let mut index: usize = 0;

    println!("{}", board.get_sided_eval());

    let stop = AtomicBool::new(false);
    let stop_arc = Arc::new(stop);


    let mut seacher = Searcher::new(&mut board, &mut move_list, &mut index, stop_arc);
    let result = seacher.search(0, 100, 10000000);
}

/*fn make_ai_data() -> Result<bool, Error> {
    let games = 10;
    let premoves = 10;

    let path = std::env::args().nth(1).unwrap_or("simple_eval_data".to_string());
    let mut simple_eval_data = BufWriter::new(std::fs::File::create(path)?);
    
    let mut board;
    let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
    let mut index = 0;
    let stop = AtomicBool::new(false);
    let stop_arc = Arc::new(stop);
    
    // let mut rng = rand::rng();

    for i in 0..games {
        board = Position::new();
        // play random moves
        for j in 0..premoves {
            generate_legal_moves(&mut board, &mut move_list, &mut index);
            if index == 0 { // game already over
                break;
            }
            let move_index = rand::random_range(0..index);
            board.do_move(move_list[move_index]);
            index = 0;
        }
        // play engine moves
        for j in 0.. {
            let fen = board.to_fen();
            let eval = negamax_search_iterative_deepening(&mut board, &mut move_list, &mut index, 0, 4, 10000000, stop_arc.clone());
            
            match eval.get_first_move() {
                Some(cmove) => {
                    index = 0;
                    if j % 5 == 0 && j != 0 { // save position with eval
                        writeln!(simple_eval_data, "{},{}", fen, eval.get_eval())?;
                    }
                    if j > 256 {
                        break;
                    }
                    board.do_move(*cmove);
                }
                None => break
            }
        }
        simple_eval_data.flush().unwrap();

        

    }

    Ok(false)
}*/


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
    /*let mut board: NormalBoard = NormalBoard::new();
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
    }*/
    
}

pub fn uci() {
    let mut board: Position = Position::new();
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
                        board = Position::from_fen(&fen_str);

                        if commands.next() == Some("moves") {
                            commands.for_each(|m| {
                                let cmove = Move::from_string(&mut board, m.to_string());
                                board.do_move(cmove);
                            });
                        }
                    }
                    "startpos" => {
                        board = Position::new();

                        if commands.next() == Some("moves") {
                            commands.for_each(|m| {
                                let cmove = Move::from_string(&mut board, m.to_string());
                                board.do_move(cmove);
                            });
                        }
                    }
                    _ => { println!("Unknown command"); }
                }
            }
            "go" => {
                let mut white_ms = 60000;
                let mut black_ms = 60000;
                if let Some(wtime) = commands.next()  {
                    if wtime == "wtime" {
                        white_ms = commands.next().unwrap().parse::<i32>().unwrap();
                        if let Some(wtime) = commands.next()  {
                            if wtime == "btime" {
                                black_ms = commands.next().unwrap().parse::<i32>().unwrap();
                            }
                        }
                    }
                }
                let mut index = 0;
                let mut move_list: [Move; MOVE_ARRAY_SIZE] = [Move::NONE; MOVE_ARRAY_SIZE];
                let mut nboard = board.clone();

                let stop = AtomicBool::new(false);
                let stop_arc = Arc::new(stop);
                let stop_arc_search = Arc::clone(&stop_arc);

                let time = if board.side_to_move() == Color::White {
                    if white_ms > 0 { white_ms as u32 } else { 60000 }
                } else {
                    if black_ms > 0 { black_ms as u32 } else { 60000 }
                };
                let handle = thread::spawn(move || {
                    let mut seacher = Searcher::new(&mut nboard, &mut move_list, &mut index, stop_arc_search);
                    let result = seacher.search(0, 100, time);
                    println!("bestmove {}", result.get_first_move().unwrap().to_string());
                    stdout().flush()
                });

                let time_for_move = ((time as f64) / 30f64 + 100f64) as u64;
                thread::sleep(Duration::from_millis(time_for_move));
                stop_arc.store(true, Ordering::Relaxed);

            }
            "quit" => {
                // shut down 
                break;
            }

            _ => panic!()
        }
    }
}
