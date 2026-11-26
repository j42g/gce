def is_in_board(file, rank):
    return 0 <= file and file <= 7 and 0 <= rank and rank <= 7

def fr_num_to_sq_str(file, rank):
    return f"{chr(65 + file)}{rank + 1}"

def sq_to_fr(sq):
    return sq % 8, sq // 8 

def fr_to_sq(file, rank):
    return rank * 8 + file

def generate_king_move_array():
    s = ""
    for sq in range(64):
        file, rank = sq_to_fr(sq)
        s += "&["
        for x in (-1,0,1):
            for y in (-1,0,1):
                if (x == 0 and y == 0):
                    continue
                new_file, new_rank = file + x, rank + y
                if not is_in_board(new_file, new_rank):
                    continue
                fr_to_sq(new_file, new_rank)
                s += "Sq::" + fr_num_to_sq_str(new_file, new_rank) + ", "
        
        s = s[:-2]    
        s += "], "
    print(s)


def generate_knight_move_array():
    offsets = [ (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (-1, 2), (1, -2), (-1, -2) ]
    s = ""
    for sq in range(64):
        file, rank = sq_to_fr(sq)
        s += "&["
        for (x, y) in offsets:
            new_file, new_rank = file + x, rank + y
            if not is_in_board(new_file, new_rank):
                continue
            fr_to_sq(new_file, new_rank)
            s += "Sq::" + fr_num_to_sq_str(new_file, new_rank) + ", "
        
        s = s[:-2]    
        s += "], "
    print(s)


generate_knight_move_array()