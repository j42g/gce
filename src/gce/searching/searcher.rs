use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::SystemTime;

use crate::gce::board::position::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;
use crate::gce::eval::eval_consts::*;
use crate::gce::moves::move_generator::MoveGenerator;

pub const MATE_SCORE: i32 = 1_000_000;
const INF: i32 = 1_000_000_000;
pub struct Searcher<'a> {
    board: &'a mut Position,
    move_list: &'a mut [Move; MOVE_ARRAY_SIZE],
    index: &'a mut usize,
    max_depth: u8,
    searched_nodes: u32,
    stop: Arc<AtomicBool>,
    move_generator: MoveGenerator,
    best_variation: VariationEval,
    transposition_table: TranspositionTable,
    history: History
}


impl<'a> Searcher<'a> {

    pub fn new(board: &'a mut Position, move_list: &'a mut [Move; MOVE_ARRAY_SIZE], index: &'a mut usize, stop: Arc<AtomicBool>) -> Self {
        let max_depth = 0;
        let searched_nodes = 0;
        let move_generator = MoveGenerator::new();
        let best_variation = VARIATION_EVAL_NONE;
        let transposition_table = TranspositionTable::new();
        let history = History::new();

        Searcher {
            board,
            move_list,
            index,
            max_depth,
            searched_nodes,
            stop,
            move_generator,
            best_variation,
            transposition_table,
            history,
        }
    }

    pub fn search(&mut self, start_depth: u8, end_depth: u8, time: u32) -> VariationEval {
        for max_depth in start_depth..end_depth {
            self.max_depth = max_depth;
            let before_search = SystemTime::now();
            let search_result = self.search_rec(0, -INF, INF);
            if !self.stop.load(Ordering::Relaxed) {
                self.best_variation = search_result;
            } else {
                if search_result.get_first_move() != None {
                    return search_result;
                }
                return self.best_variation.clone();
            }
            println!("Time passed since start: {}ms, depth: {}, line: {}, nodes: {}", before_search.elapsed().unwrap_or_default().as_millis(), max_depth, self.best_variation.to_string(), self.searched_nodes);
            if self.best_variation.get_eval().abs() > MATE_SCORE - 1000 || before_search.elapsed().unwrap_or_default().as_millis() as f64 > (time as f64) / 30f64 + 100f64 {
                //println!("Forced checkmate found");
                break;
            }
        }
        return self.best_variation.clone();
    }

    fn search_rec(&mut self, curr_depth: u8, mut alpha: i32, mut beta: i32) -> VariationEval {
        if self.searched_nodes & 0xFFFF == 0 && self.stop.load(Ordering::Relaxed){
            return VariationEval::new(Vec::new(), 0);
        }
        // Transposition table hit?
        let mut tt_move = None;
        let board_hash = self.board.get_hash();
        let tt_entry = self.transposition_table[board_hash];
        let alpha_orig = alpha;
        let beta_orig = beta;
        if tt_entry.get_hash() == board_hash {
            let tt_eval = tt_entry.get_eval();
            let tt_searched_depth = tt_entry.get_searched_depth();
            if self.max_depth - curr_depth <= tt_searched_depth { // can be used directly
                match tt_entry.get_nodetype() {
                    NodeType::Exact => return VariationEval::new(vec![tt_entry.get_best()], tt_eval),
                    NodeType::UpperBound => beta = beta.min(tt_eval),
                    NodeType::LowerBound => alpha = alpha.max(tt_eval),
                }
                if alpha >= beta { return VariationEval::new(vec![tt_entry.get_best()], tt_eval) }
            }
            tt_move = Some(tt_entry.get_best());
        }

        self.searched_nodes += 1;
        if curr_depth != 0 && self.board.is_draw() {
            return VariationEval::new(Vec::new(), 0);
        }
        if self.board.in_check() && curr_depth >= self.max_depth + 10 {
            let eval  = self.board.get_sided_eval();
            return VariationEval::new(Vec::new(), eval);
        }
        if curr_depth >= self.max_depth && !self.board.in_check() {
            return self.capture_only(curr_depth, alpha, beta);
        }
        
        let start_index = *self.index;
        // 50-move rule
        if self.board.get_fifty_move_rule() >= 100 && curr_depth > 0 {
            // is checkmate
            let king_sq = self.board.get_king_sq(self.board.side_to_move());
            if !self.board.is_attacked(king_sq, if self.board.side_to_move() == Color::White {Color::Black} else {Color::White}) { // not in check, hence not checkmate
                return VariationEval::new(Vec::new(), 0);
            }
            self.move_generator.generate_legal_moves(self.board, self.move_list, self.index);
            if start_index == *self.index {
                return VariationEval::new(Vec::new(), -MATE_SCORE + (curr_depth as i32)); 
            } else {
                *self.index = start_index;
                return VariationEval::new(Vec::new(), 0);
            }
        }
        
        let mut legal_move_count = 0;
        
        let mut best_value = -INF;
        let mut best_variation = VARIATION_EVAL_NONE;
 
        let targets = !self.board.get_color_pieces(self.board.side_to_move());
        self.move_generator.generate_all_moves(self.board, self.move_list, self.index, targets);

        // move sorting
        let first_move = if curr_depth == 0 { // tt move TODO: Do not generate moves, first try the TT move.
            self.best_variation.get_first_move().or(tt_move)
        } else {
            tt_move
        };
        self.sort_moves(start_index, *self.index);
        if let Some(cmove) = first_move {
            self.sort_move_to_first(start_index, *self.index, cmove);
        }

        // play all moves
        for i in start_index..*self.index {
            let cmove = self.move_list[i];
            let undo_move_info = self.board.do_move(cmove);

            if self.was_move_illegal(cmove) {
                self.board.undo_move(undo_move_info);
                continue;
            }

            legal_move_count +=1;
            let mut child_variation_eval = self.search_rec(curr_depth + 1, -beta, -alpha);
            self.board.undo_move(undo_move_info);
            if self.searched_nodes & 0xFFFF == 0 && self.stop.load(Ordering::Relaxed){
                *self.index = start_index;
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
                        // update history
                        let color = self.board.side_to_move().flip(); // move is for the other color
                        let remaining_depth = (self.max_depth - curr_depth) as i16;
                        let bonus = remaining_depth*remaining_depth;

                         // bonus to good
                        self.history.update(self.board.side_to_move(), cmove.from_sq(), cmove.to_sq(), bonus);
                        // penality to bad
                        for j in start_index..i {
                            let dmove = self.move_list[j];
                            self.history.update(color, dmove.from_sq(), dmove.to_sq(), -bonus);
                        }
                        break;
                    }
                }
            
            }
        }

        let nodetype = if best_value <=  alpha_orig {
            NodeType::UpperBound
        } else if best_value >= beta_orig {
            NodeType::LowerBound
        } else {
            NodeType::Exact
        };

        *self.index = start_index;
        if legal_move_count == 0 { // no legal moves
            let eval = if self.board.in_check() {
                -MATE_SCORE + (curr_depth as i32)
            } else {
                0
            };
            return VariationEval::new(Vec::new(), eval);
        }
        let searched_depth = self.max_depth - curr_depth;
        if tt_entry.get_searched_depth() < searched_depth { self.transposition_table[board_hash] = TTEntry::new(board_hash, searched_depth, best_variation.get_first_move().unwrap(), best_variation.get_eval(), nodetype); }
        best_variation
    }

    fn capture_only(&mut self, curr_depth: u8, mut alpha: i32, beta: i32) -> VariationEval {
        if self.searched_nodes & 0xFFFF == 0 && self.stop.load(Ordering::Relaxed){
            return VariationEval::new(Vec::new(), 0);
        }
        self.searched_nodes += 1;
        if curr_depth != 0 && self.board.is_draw() {
            return VariationEval::new(Vec::new(), 0);
        }
        if self.board.in_check() && curr_depth >= self.max_depth + 10 {
            let eval  = self.board.get_sided_eval();
            return VariationEval::new(Vec::new(), eval);
        }

        let start_index = *self.index;

        
        let in_check = self.board.in_check();
        let mut legal_move_count = 0; // only needed when in_check, and only counts
        let mut best_value;
        let mut best_variation;
        if in_check { // don't use static eval when in check
            best_value  = -INF;
            best_variation = VariationEval::new(Vec::new(), best_value);
        } else {
            best_value  = self.board.get_sided_eval();
            best_variation = VariationEval::new(Vec::new(), best_value);
        }
        if best_value > alpha {
            alpha = best_value;
            if alpha >= beta {
                return best_variation;
            }
        }
        
        let targets = !self.board.get_color_pieces(self.board.side_to_move());
        self.move_generator.generate_all_moves(self.board, self.move_list, self.index, targets);
        self.sort_moves(start_index, *self.index);
        for i in start_index..*self.index {
            let cmove = self.move_list[i];
            if !in_check {
                let interesting = self.board.at_sq(cmove.to_sq()).piecetype() != PieceType::NoPieceType
                    || cmove.movetype() == MoveType::EnPassant
                    || cmove.movetype() == MoveType::Promotion;
                if !interesting {
                    continue; // no do_move needed
                }
            }

            let undo_move_info = self.board.do_move(cmove);
            if self.was_move_illegal(cmove) {
                self.board.undo_move(undo_move_info);
                continue;
            }
            legal_move_count += 1;

            let mut child_variation_eval = self.capture_only(curr_depth + 1, -beta, -alpha);
            self.board.undo_move(undo_move_info);
            if self.searched_nodes & 0xFFFF == 0 && self.stop.load(Ordering::Relaxed){
                *self.index = start_index;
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
        *self.index = start_index;
        if in_check && legal_move_count == 0 {
            return VariationEval::new(Vec::new(), -MATE_SCORE + curr_depth as i32);
        }
        best_variation
    }

    fn sort_moves(&mut self, start_index: usize, end_index: usize) {
        let board = &*self.board;
        self.move_list[start_index..end_index]
        .sort_unstable_by_key(|m| {
            std::cmp::Reverse(Searcher::grade_move(&self.history, board, *m))
        });
    }

    fn grade_move(history: &History, board: &Position, cmove: Move) -> i32 {
        let from_sq = cmove.from_sq();
        let to_sq = cmove.to_sq();
        let captured = board.at_sq(to_sq);
        let capturer = board.at_sq(from_sq);
        if captured != Piece::NoPiece {
            (PIECE_EVAL_UNBAISED[captured.index()] << 4) - PIECE_EVAL_UNBAISED[capturer.index()]
        } else {
            history.get(board.side_to_move(), from_sq, to_sq) as i32
        }
    }

    fn sort_move_to_first(&mut self, start_index: usize, end_index: usize, cmove: Move) {
        let top_move = self.move_list[start_index];
        for i in start_index..end_index {
            if self.move_list[i] == cmove {
                self.move_list[start_index] = cmove;
                self.move_list[i] = top_move;
                return;
            }
        }
    }

    fn was_move_illegal(&self, cmove: Move) -> bool {
        if cmove.movetype() == MoveType::Castling {
            match cmove {
                Move::WHITE_KINGSIDE_CASTLE => {
                    if self.board.is_attacked(Sq::E1, Color::Black) || self.board.is_attacked(Sq::F1, Color::Black) || self.board.is_attacked(Sq::G1, Color::Black) {
                        return true;
                    }
                }
                Move::WHITE_QUEENSIDE_CASTLE => {
                    if self.board.is_attacked(Sq::C1, Color::Black) || self.board.is_attacked(Sq::D1, Color::Black) || self.board.is_attacked(Sq::E1, Color::Black) {
                        return true;
                    }
                }
                Move::BLACK_KINGSIDE_CASTLE => {
                    if self.board.is_attacked(Sq::E8, Color::White) || self.board.is_attacked(Sq::F8, Color::White) || self.board.is_attacked(Sq::G8, Color::White) {
                        return true;
                    }
                }
                Move::BLACK_QUEENSIDE_CASTLE => {
                    if self.board.is_attacked(Sq::C8, Color::White) || self.board.is_attacked(Sq::D8, Color::White) || self.board.is_attacked(Sq::E8, Color::White) {
                        return true;
                    }
                }
                _ => panic!("In castling branch without being a castle, {}, type: {}", cmove.to_string(), cmove.movetype() as u16)
            }
        }
        let (our_side, attacking_side) = match self.board.side_to_move() {
            Color::White => (Color::Black, Color::White),
            Color::Black => (Color::White, Color::Black),
        };
        let king_sq = self.board.get_king_sq(our_side);
        return self.board.is_attacked(king_sq, attacking_side);
    }

}