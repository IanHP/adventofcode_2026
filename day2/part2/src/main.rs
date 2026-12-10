use std::collections::HashMap;


fn main() {
    // read in the string
    let path: String = "day2/input.txt".to_string();
    let input: String = read_file(&path);
    // create hashmap. Index --> count
    let mut index_count: HashMap<char, usize> = HashMap::new();
    for instruction in input.chars() {
        let new_size: usize = match index_count.get(&instruction) {
            Some(i) => *i + 1,
            None => 1,
        };
        index_count.insert(instruction, new_size);
    }
    println!("{index_count:?}");
    // create new instructions list
    let mut new_instructs: Vec<char> = Vec::new();
    for val in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count: usize = match index_count.get(&val) {
            Some(i) => *i,
            None => 0
        };
        if count == 0 {
            continue;
        }
        new_instructs.extend(std::iter::repeat(val).take(count));
    }
    println!("{new_instructs:?}");
    // go through each char, determine impact
    let mut prev: char = 'r';
    let mut distance: usize = 0;
    for instruction in new_instructs {
        let impact: usize = calc_distance(prev, instruction);
        prev = instruction;
        distance = distance + impact;
    }

    
    println!("{distance}");
}


fn calc_distance(prev: char, instruction: char) -> usize {
    let order: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let prev_loc: usize = order.iter().position(|&x| x == prev).unwrap();
    let instruct_loc: usize = order.iter().position(|&x| x == instruction).unwrap();
    if instruct_loc > prev_loc {
        instruct_loc - prev_loc
    } else {
        6 - (prev_loc - instruct_loc)
    }
}


fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
