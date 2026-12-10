

fn main() {
    // read in the string
    let path: String = "day2/input.txt".to_string();
    let input: String = read_file(&path);
    // turn into a list
    let instructions = input.chars();
    // go through each char, determine impact
    let mut prev: char = 'r';
    let mut distance: usize = 0;
    for instruction in instructions {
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
