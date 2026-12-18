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

pub struct Searcher {
    board: Position,
    move_list: [Move; MOVE_ARRAY_SIZE],
    index: usize,
    max_depth: u8,
    searched_nodes: u32
} 