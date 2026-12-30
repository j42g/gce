use crate::gce::board::position::*;
use crate::gce::board::types::*;
use crate::gce::board::types::Square as Sq;


pub(crate) static KNIGHT_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let offsets = [ (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (-1, 2), (1, -2), (-1, -2) ];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let orig_sq = Square::from_u8(sq_idx);
        let mut offset_idx = 0;
        while offset_idx < 8 {
            let dir= offsets[offset_idx];

            let n_file = dir.0 + orig_sq.get_file() as i8;
            let n_rank = dir.1 + orig_sq.get_rank() as i8;

            if 0 <= n_file && n_file < 8 && 0 <= n_rank && n_rank < 8  {
                bbs[sq_idx as usize].bitor_assign_c(BitBoard::from_sq(Square::from_i8(n_file + (n_rank << 3))));
            }
            offset_idx += 1;
        }
        sq_idx += 1;
    }
    bbs
};

pub(crate) static KING_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut i = 0;
    while i < 64 {
        let orig_sq = Square::from_u8(i);
        let mut x = -1;
        while x <= 1 {
            let mut y = -1;
            while y <= 1 {
                let n_file = x + orig_sq.get_file() as i8;
                let n_rank = y + orig_sq.get_rank() as i8;
                if 0 <= n_file && n_file < 8 && 0 <= n_rank && n_rank < 8  {
                    bbs[i as usize].bitor_assign_c(BitBoard::from_sq(Square::from_i8(n_file + (n_rank << 3))));
                }
                y += 1;
            }
            x += 1;
        }
        i += 1;
    }
    bbs
};

pub(crate) static FILE_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0x0101010101010101;

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {
            bbs[file + (rank << 3)] = BitBoard::new(initial << file);
            file += 1;
        }
        rank += 1;
    }

    bbs
};

pub(crate) static RANK_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0xff;

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {
            bbs[file + (rank << 3)] = BitBoard::new(initial << (rank << 3));
            file += 1;
        }
        rank += 1;
    }
    bbs
};

pub(crate) static MAIN_DIAGONAL_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0x8040201008040201u64; // diagonal from A1 to H8

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {

            let offset = (rank as i8) - (file as i8);

            if offset >= 0 {
                bbs[file + (rank << 3)] = BitBoard::new(initial << (offset << 3));
            } else {
                bbs[file + (rank << 3)] = BitBoard::new(initial >> (offset.abs() << 3));
            }

            file += 1;
        }
        rank += 1;
    }

    bbs
};

pub(crate) static ANTI_DIAGONAL_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let initial = 0x102040810204080u64; // diagonal from A8 to H1

    let mut rank = 0;
    while rank < 8 {
        let mut file = 0;
        while file < 8 {

            let offset = (rank as i8) + (file as i8) - 7;

            if offset >= 0 {
                bbs[file + (rank << 3)] = BitBoard::new(initial << (offset << 3));
            } else {
                bbs[file + (rank << 3)] = BitBoard::new(initial >> (offset.abs() << 3));
            }

            file += 1;
        }
        rank += 1;
    }

    bbs
};

pub(crate) static ROOK_ATTACK_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let sq = BitBoard::ONE.shl_c(sq_idx);
        bbs[sq_idx] = (FILE_MASKS[sq_idx].bitor_c(RANK_MASKS[sq_idx])).bitand_c( sq.not_c() );
        sq_idx += 1;
    }
    bbs
};

pub(crate) static BISHOP_ATTACK_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let sq = BitBoard::ONE.shl_c(sq_idx);
        bbs[sq_idx].bitor_assign_c(MAIN_DIAGONAL_MASKS[sq_idx]);
        bbs[sq_idx].bitor_assign_c(ANTI_DIAGONAL_MASKS[sq_idx]);
        bbs[sq_idx].bitand_assign_c(sq.not_c());
        sq_idx += 1;
    }
    bbs
};

pub(crate) static QUEEN_MASKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut i = 0;
    while i < 64 {
        bbs[i] = ROOK_ATTACK_MASKS[i].bitor_c(BISHOP_ATTACK_MASKS[i]);
        i += 1;
    }
    bbs
};

pub(crate) static RANK_ATTACKS: [[BitBoard; 64]; 8] = { // [file][blockers] // where blocker is 01111110 within a rank
    let mut bbs = [[BitBoard::ZERO; 64]; 8];

    let mut file = 0;
    while file < 8 {
        let mut blockers_idx = 0;
        while blockers_idx < 64 {
            let slider = BitBoard::ONE.shl_c(file);

            let blockers = BitBoard::new(((blockers_idx as u64) << 1));

            let attacks = (blockers.wrapping_sub(slider.shl_c(1)))
                                    .bitxor_c(
                                        blockers.reverse_bits()
                                            .wrapping_sub(slider.reverse_bits().shl_c(1))
                                            .reverse_bits()
                                    );
            bbs[file][blockers_idx] =  attacks.bitand_c(RANK_MASKS[0]);
            blockers_idx += 1;
        }
        file += 1;
    }

    bbs
};

pub(crate) static MAIN_DIAGONAL_ATTACKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let sq = BitBoard::ONE.shl_c(sq_idx);

        bbs[sq_idx] = MAIN_DIAGONAL_MASKS[sq_idx].bitand_c(sq.not_c());
        sq_idx += 1;
    }
    bbs
};

pub(crate) static ANTI_DIAGONAL_ATTACKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let sq = BitBoard::ONE.shl_c(sq_idx);

        bbs[sq_idx] = ANTI_DIAGONAL_MASKS[sq_idx].bitand_c(sq.not_c());
        sq_idx += 1;
    }
    bbs
};

pub(crate) static FILE_ATTACKS: [BitBoard; 64] = {
    let mut bbs = [BitBoard::ZERO; 64];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let sq = BitBoard::ONE.shl_c(sq_idx);

        bbs[sq_idx] = FILE_MASKS[sq_idx].bitand_c(sq.not_c());
        sq_idx += 1;
    }
    bbs
};


#[derive(Debug, Clone, Copy, PartialEq)]
struct DualMagic {
    main_diagonal: BitBoard,
    anti_diagonal: BitBoard,
    file: BitBoard,
    square: BitBoard,
}

pub(crate) static DUAL_MAGICS: [DualMagic; 64] = {
    let mut bbs = [DualMagic {
            main_diagonal: BitBoard::ZERO,
            anti_diagonal: BitBoard::ZERO,
            file: BitBoard::ZERO,
            square: BitBoard::ZERO,
        }; 64];

    let mut sq_idx = 0;
    while sq_idx < 64 {
        let sq = BitBoard::ONE.shl_c(sq_idx);

        bbs[sq_idx] = DualMagic {
            main_diagonal: MAIN_DIAGONAL_MASKS[sq_idx].bitand_c(sq.not_c()),
            anti_diagonal: ANTI_DIAGONAL_MASKS[sq_idx].bitand_c(sq.not_c()),
            file: FILE_MASKS[sq_idx].bitand_c(sq.not_c()),
            square: sq,
        };
        sq_idx += 1;
    }
    bbs
};

#[inline(always)]
fn slide_attacks(sq: Square, blockers: BitBoard) -> (BitBoard, BitBoard) {
    let masks = DUAL_MAGICS[sq.index()];

    // rank attacks separately
    let shift = BitBoard::new((sq.to_u8() & 0b111000) as u64);
    let blockers6 = ((blockers >> shift) & BitBoard::new(0b01111110)) >> BitBoard::ONE;
    let rank_attacks = RANK_ATTACKS[sq.get_file().index()][blockers6.get_bb() as usize] << shift;

    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))] {

    }

    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))] {
        // classic hyperbola
        let rook_rev = masks.square.swap_bytes();
        let hyperbola = |mask: BitBoard| { // mask does not include the slider
            let blockers_rel = mask & blockers;
            let foward = blockers_rel.wrapping_sub(masks.square);
            let backward = (blockers_rel.swap_bytes().wrapping_sub(rook_rev)).swap_bytes();
            return (foward ^ backward) & mask;
        };

        return (hyperbola(MAIN_DIAGONAL_ATTACKS[sq.index()]) | hyperbola(ANTI_DIAGONAL_ATTACKS[sq.index()]), hyperbola(FILE_ATTACKS[sq.index()]) | rank_attacks);
    }
}

#[inline(always)]
pub fn bishop_attacks(sq: Square, blockers: BitBoard) -> BitBoard {
    slide_attacks(sq, blockers).0
}

#[inline(always)]
pub fn rook_attacks(sq: Square, blockers: BitBoard) -> BitBoard {
    slide_attacks(sq, blockers).1
}

#[inline(always)]
pub fn queen_attacks(sq: Square, blockers: BitBoard) -> BitBoard {
    let (diags, straights) = slide_attacks(sq, blockers);
    diags | straights
}










