use std::env::var;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::SystemTime;

use crate::gce::board::normal_board::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;
use crate::gce::eval::simple_eval::*;
use crate::gce::moves::move_generation::*;

pub const MATE_SCORE: i32 = 1_000_000;
const INIT_MAX_DEPTH: u8 = 4;
const INF: i32 = 1_000_000_000;


pub fn search(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, max_depth: u8)  {
    let mut best_move;
    let mut moves;
    for depth in 0.. {
        moves = rec_search(board, move_list, index, max_depth, 0);
        best_move = if board.side_to_move() == Color::White {
            moves.iter().max_by_key(|e| e.get_eval())
        } else {
            moves.iter().min_by_key(|e| e.get_eval())
        }
    }
    
}

fn rec_search(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, max_depth: u8, curr_depth: u8) -> Vec<MoveEval> {
    let mut eval_moves = Vec::new();
    let start_index = *index;
    generate_legal_moves(board, move_list, index); // This is bad, because this plays the moves, which we will do again here.
    for i in start_index..*index {
        let undo_info = board.do_move(move_list[i]);
        let eval = if curr_depth + 1 < max_depth || board.in_check() {
            let eval_opt = match board.side_to_move() {
                Color::White => rec_search(board, move_list, index, max_depth, curr_depth + 1).iter().map(|i| i.get_eval()).max(),
                Color::Black => rec_search(board, move_list, index, max_depth, curr_depth + 1).iter().map(|i| i.get_eval()).min(),
            };

            match eval_opt {
                Some(t) => t,
                None => match (board.side_to_move(), board.in_check()) {
                    (Color::White, true) => i32::MIN + (board.get_ply() as i32), // checkmate
                    (Color::Black, true) => i32::MAX - (board.get_ply() as i32), // checkmate
                    (_, false) => 0, // stalemate
                },
            }
        } else {
            eval(board)
        };
        eval_moves.push(MoveEval::create(move_list[i], eval));
        board.undo_move(undo_info);
    }
    *index = start_index;
    eval_moves
}

pub fn negamax_search_iterative_deepening(
    board: &mut Position,
    move_list: &mut [Move; MOVE_ARRAY_SIZE],
    index: &mut usize,
    start_depth: u8,
    end_depth: u8,
    time: u32,
    stop: Arc<AtomicBool>) -> VariationEval {
    let alpha = -INF;
    let beta = INF;
    let mut best_variation = VARIATION_EVAL_NONE;
    for max_depth in start_depth..end_depth {
        let before_search = SystemTime::now();
        let mut node_counter = 0;
        let search_result = match best_variation.get_first_move() {
            Some(best_move) => negamax_search_pseudo_legal::<true, false>(board, move_list, index, max_depth, 0, alpha, beta, *best_move, &mut node_counter, &stop),
            None => negamax_search_pseudo_legal::<true, false>(board, move_list, index, max_depth, 0, alpha, beta, MOVE_NONE, &mut node_counter, &stop),
        };
        if !stop.load(Ordering::Relaxed) {
            best_variation = search_result;
        } else {
            if search_result.get_first_move() != None {
                return search_result;
            }
            return best_variation;
        }
        println!("Time passed since start: {}ms, depth: {}, line: {}, nodes: {}", before_search.elapsed().unwrap_or_default().as_millis(), max_depth, best_variation.to_string(), node_counter);
        if best_variation.get_eval().abs() > MATE_SCORE - 1000 || before_search.elapsed().unwrap_or_default().as_millis() as f64 > (time as f64) / 30f64 + 100f64 {
            //println!("Forced checkmate found");
            break;
        }
    }
    best_variation
}

fn sort_move_to_first(move_list: &mut [Move; MOVE_ARRAY_SIZE], start_index: usize, end_index: usize, cmove: Move) {
    let top_move = move_list[start_index];
    for i in start_index..end_index {
        if move_list[i] == cmove {
            move_list[start_index] = cmove;
            move_list[i] = top_move;
            return;
        }
    }

}

fn negamax_search_all_with_start_move(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, max_depth: u8, curr_depth: u8, smove: Move) -> Vec<VariationEval> {
    let mut alpha = -INF;
    let beta = INF;
    let mut evals = Vec::new();
    let start_index = *index;
    generate_legal_moves(board, move_list, index);
    sort_move_to_first(move_list, start_index, *index, smove);
    let mut best_value = -INF;
    for i in start_index..*index {
        let cmove = move_list[i];
        let undo_move_info = board.do_move(cmove);
        let mut child_variation_eval = negamax_search(board, move_list, index, max_depth, curr_depth + 1, -beta, -alpha);
        board.undo_move(undo_move_info);
        child_variation_eval.flip();
        child_variation_eval.prepend_move(cmove);
        if child_variation_eval.get_eval() > best_value {
            best_value = child_variation_eval.get_eval();
            if best_value > alpha {
                alpha = best_value;
            }
        }
        evals.push(child_variation_eval);
    }
    *index = start_index;
    evals.sort_by_key(|e| -e.get_eval());
    evals
}

fn negamax_search_all(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, max_depth: u8, curr_depth: u8) -> Vec<VariationEval> {
    let mut alpha = -INF;
    let beta = INF;
    let mut evals = Vec::new();
    let start_index = *index;
    generate_legal_moves(board, move_list, index);
    let mut best_value = -INF;
    for i in start_index..*index {
        let cmove = move_list[i];
        let undo_move_info = board.do_move(cmove);
        let mut child_variation_eval = negamax_search(board, move_list, index, max_depth, curr_depth + 1, -beta, -alpha);
        board.undo_move(undo_move_info);
        child_variation_eval.flip();
        child_variation_eval.prepend_move(cmove);
        if child_variation_eval.get_eval() > best_value {
            best_value = child_variation_eval.get_eval();
            if best_value > alpha {
                alpha = best_value;
            }
        }
        evals.push(child_variation_eval);
    }
    *index = start_index;
    evals.sort_by_key(|e| -e.get_eval());
    evals
}

fn negamax_search_pseudo_legal<const START_MOVE: bool, const CAPTURE_ONLY: bool>(
    board: &mut Position,
    move_list: &mut [Move; MOVE_ARRAY_SIZE],
    index: &mut usize,
    max_depth: u8,
    curr_depth: u8,
    mut alpha: i32,
    beta: i32,
    smove: Move,
    mut node_counter: &mut u32,
    stop: &Arc<AtomicBool>) -> VariationEval
    {
    
    if *node_counter & 0xFFFF == 0 && stop.load(Ordering::Relaxed){
        return VariationEval::create(Vec::new(), 0);
    }
    *node_counter += 1;
    if curr_depth != 0 && board.is_draw() {
        return VariationEval::create(Vec::new(), 0);
    }
    if !CAPTURE_ONLY {
        if board.in_check() && curr_depth >= max_depth + 10 {
            let eval  = if board.side_to_move() == Color::White {
                board.get_eval()
            } else {
                -board.get_eval()
            };
            return VariationEval::create(Vec::new(), eval);
        }
        if curr_depth >= max_depth && !board.in_check() {
            return negamax_search_pseudo_legal::<false, true>(board, move_list, index, max_depth, curr_depth, alpha, beta, MOVE_NONE, &mut node_counter, &stop);
        }
    }
    let start_index = *index;
    // 50-move rule
    if !CAPTURE_ONLY {
        if board.get_fifty_move_rule() >= 100 && curr_depth > 0 {
            // is checkmate
            let moving_side_king = if board.side_to_move() == Color::White {Piece::WKing} else {Piece::BKing};
            let king_sq = board.get_sq_of(moving_side_king)[0];
            if !board.is_attacked(king_sq, if board.side_to_move() == Color::White {Color::Black} else {Color::White}) { // not in check, hence not checkmate
                return VariationEval::create(Vec::new(), 0);
            }
            generate_legal_moves(board, move_list, index);
            if start_index == *index {
            *index = start_index;
                return VariationEval::create(Vec::new(), -MATE_SCORE + (curr_depth as i32)); 
            } else {
                *index = start_index;
                return VariationEval::create(Vec::new(), 0);
            }
        }
    }
    let mut legal_move_count = 0;
    let mut best_value = -INF;
    let mut best_variation = VARIATION_EVAL_NONE;
    if CAPTURE_ONLY {
        let eval  = if board.side_to_move() == Color::White {
            board.get_eval()
        } else {
            -board.get_eval()
        };
        best_variation = VariationEval::create(Vec::new(), eval);
        best_value = eval;
        if best_value > alpha {
            alpha = best_value;
            if alpha >= beta {
                return best_variation;
            }
        }
    }   
    generate_all_moves(board, move_list, index);
    sort_moves(board, move_list, start_index, *index);
    if START_MOVE && smove != MOVE_NONE {
        sort_move_to_first(move_list, start_index, *index, smove);
    }
    for i in start_index..*index {
        let cmove = move_list[i];
        if CAPTURE_ONLY {
            if  board.at_sq(cmove.to_sq()).piecetype() == PieceType::NoPieceType && cmove.movetype() != MoveType::EnPassant && cmove.movetype() != MoveType::Promotion {
                continue;
            }
        }
        let moving_side_king = if board.side_to_move() == Color::White {Piece::WKing} else {Piece::BKing};
        let undo_move_info = board.do_move(cmove);
        // was move legal?
        if cmove.movetype() == MoveType::Castling {
            match cmove {
                Move::WHITE_KINGSIDE_CASTLE => {
                    if board.is_attacked(Sq::E1, Color::Black) || board.is_attacked(Sq::F1, Color::Black) || board.is_attacked(Sq::G1, Color::Black) {
                        board.undo_move(undo_move_info);
                        continue;
                    }
                }
                Move::WHITE_QUEENSIDE_CASTLE => {
                    if board.is_attacked(Sq::C1, Color::Black) || board.is_attacked(Sq::D1, Color::Black) || board.is_attacked(Sq::E1, Color::Black) {
                        board.undo_move(undo_move_info);
                        continue;
                    }
                }
                Move::BLACK_KINGSIDE_CASTLE => {
                    if board.is_attacked(Sq::E8, Color::White) || board.is_attacked(Sq::F8, Color::White) || board.is_attacked(Sq::G8, Color::White) {
                        board.undo_move(undo_move_info);
                        continue;
                    }
                }
                Move::BLACK_QUEENSIDE_CASTLE => {
                    if board.is_attacked(Sq::C8, Color::White) || board.is_attacked(Sq::D8, Color::White) || board.is_attacked(Sq::E8, Color::White) {
                        board.undo_move(undo_move_info);
                        continue;
                    }
                }
                _ => panic!("In castling branch without being a castle, {}, type: {}", cmove.to_string(), cmove.movetype() as u16)
            }
        }
        let king_sq = board.get_sq_of(moving_side_king)[0];
        if board.is_attacked(king_sq, board.side_to_move()) {
            board.undo_move(undo_move_info);
            continue;
        }
        // legal check end
        if !CAPTURE_ONLY {
            legal_move_count +=1;
        }
        let mut child_variation_eval = negamax_search_pseudo_legal::<false, CAPTURE_ONLY>(board, move_list, index, max_depth, curr_depth + 1, -beta, -alpha, MOVE_NONE, &mut node_counter, &stop);
        board.undo_move(undo_move_info);
        if *node_counter & 0xFFFF == 0 && stop.load(Ordering::Relaxed){
            *index = start_index;
            return best_variation;
        }
        child_variation_eval.flip();
        child_variation_eval.prepend_move(cmove);
        if child_variation_eval.get_eval() > best_value {
            best_value = child_variation_eval.get_eval();
            best_variation = child_variation_eval;
            if best_value > alpha {
                alpha = best_value;
                if alpha >= beta {
                    break;
                }
            }
        
        }
    }
    *index = start_index;
    if !CAPTURE_ONLY {
        if legal_move_count == 0 { // no legal moves
            let eval = if board.in_check() {
                -MATE_SCORE + (curr_depth as i32)
            } else {
                0
            };
            return VariationEval::create(Vec::new(), eval);
        }
    }
    best_variation
}

fn negamax_search_with_start_move(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, max_depth: u8, curr_depth: u8, mut alpha: i32, beta: i32, smove: Move) -> VariationEval {
    if curr_depth >= max_depth && !board.in_check() {
        let eval  = if board.side_to_move() == Color::White {
            eval(board)
        } else {
            -eval(board)
        };
        return VariationEval::create(Vec::new(), eval);
    } 
    let start_index = *index;
    generate_legal_moves(board, move_list, index);
    sort_move_to_first(move_list, start_index, *index, smove);
    if *index == start_index { // no legal moves
        let eval = if board.in_check() {
            -MATE_SCORE + (curr_depth as i32)
        } else {
            0
        };
        return VariationEval::create(Vec::new(), eval);
    }
    let mut best_value = -INF;
    let mut best_variation = VARIATION_EVAL_NONE;
    for i in start_index..*index {
        let cmove = move_list[i];
        let undo_move_info = board.do_move(cmove);
        let mut child_variation_eval = negamax_search(board, move_list, index, max_depth, curr_depth + 1, -beta, -alpha);
        board.undo_move(undo_move_info);
        child_variation_eval.flip();
        child_variation_eval.prepend_move(cmove);
        if child_variation_eval.get_eval() > best_value {
            best_value = child_variation_eval.get_eval();
            best_variation = child_variation_eval;
            if best_value > alpha {
                alpha = best_value;
                if alpha >= beta {
                    break;
                }
            }
        
        }
    }
    *index = start_index;
    best_variation
}

fn negamax_search(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], index: &mut usize, max_depth: u8, curr_depth: u8, mut alpha: i32, beta: i32) -> VariationEval {
    if curr_depth >= max_depth && !board.in_check() {
        let eval  = if board.side_to_move() == Color::White {
            eval(board)
        } else {
            -eval(board)
        };
        return VariationEval::create(Vec::new(), eval);
    } 
    let start_index = *index;
    generate_legal_moves(board, move_list, index);
    sort_moves(board, move_list, start_index, *index);
    if *index == start_index { // no legal moves
        let eval = if board.in_check() {
            -MATE_SCORE + (curr_depth as i32)
        } else {
            0
        };
        return VariationEval::create(Vec::new(), eval);
    }
    let mut best_value = -INF;
    let mut best_variation = VARIATION_EVAL_NONE;
    for i in start_index..*index {
        let cmove = move_list[i];
        let undo_move_info = board.do_move(cmove);
        let mut child_variation_eval = negamax_search(board, move_list, index, max_depth, curr_depth + 1, -beta, -alpha);
        board.undo_move(undo_move_info);
        child_variation_eval.flip();
        child_variation_eval.prepend_move(cmove);
        if child_variation_eval.get_eval() > best_value {
            best_value = child_variation_eval.get_eval();
            best_variation = child_variation_eval;
            if best_value > alpha {
                alpha = best_value;
                if alpha >= beta {
                    break;
                }
            }
        
        }
    }
    *index = start_index;
    best_variation
}

fn sort_moves(board: &mut Position, move_list: &mut [Move; MOVE_ARRAY_SIZE], start_index: usize, end_index: usize) {
    move_list[start_index..end_index].sort_by_key(|m| -grade_move(board, *m));
}

fn grade_move(board: &Position, cmove: Move) -> i32 {
    let captured = board.at_sq(cmove.to_sq());
    let capturer = board.at_sq(cmove.from_sq());
    return (PIECE_EVAL_UNBAISED[captured as usize] << 4) - PIECE_EVAL_UNBAISED[capturer as usize];
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    pub fn test_starting_pos_eval() {
        let mut board = Position::from_fen("r1bqkbnr/ppp2ppp/2np4/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 4");
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //let mut res = search(&mut board, &mut move_list, &mut index, 4);
        /*res.sort_by(|T, S| T.get_eval().cmp(&S.get_eval()));
        for move_eval in res {
            println!(
                "Move: {}, Eval: {}",
                move_eval.get_cmove().to_string(),
                move_eval.get_eval()
            );
        }*/
    }

    #[test]
    pub fn test_negamax_search() { // r3r1k1/p4ppp/2p2n2/1p6/3P1qb1/2NQ2R1/PPB2PP1/R1B3K1 b - - 6 18
        let mut board = Position::from_fen("6k1/5ppp/8/8/8/1rrrr3/8/R5K1 w - - 0 1");
        let mut move_list: [Move; MOVE_ARRAY_SIZE] = [MOVE_NONE; MOVE_ARRAY_SIZE];
        let mut index: usize = 0;
        //let res = negamax_search_iterative_deepening(&mut board, &mut move_list, &mut index, 5000);
        //println!("{}", res.to_string());
    }
}