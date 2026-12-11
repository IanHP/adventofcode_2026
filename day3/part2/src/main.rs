

fn main() {
    // read in file
    let input: String = read_file(&"day3/input.txt".to_string());
    // create table (constant time tree searcher)
    let table = create_tree_table(&input);
    // create list of each tree position
    let tree_list = create_tree_list(&table);
    // size of box
    let last_row = table.len();
    let last_col = table[0].len();
    // go through each tree
    let mut square_count = 0;
    for [row_init, col_init] in tree_list.iter() {
        // go through every other tree (to the right> and under=)
        for [row_2, col_2] in tree_list.iter() {
            if row_2 >= row_init && col_2 > col_init {
                // find change
                let drow = row_2 - row_init;
                let dcol = col_2 - col_init;
                // new points
                let mut left_col = 0;
                if col_init >= &drow {
                    left_col = col_init - drow;
                } else {continue}
                let left_row = row_init + dcol;
                
                let mut bot_col = 0;
                if col_init + dcol >= drow {
                    bot_col = col_init + dcol - drow;
                } else {continue};
                let bot_row = row_init + dcol + drow;
                if left_row<last_row && bot_col<last_col && bot_row<last_row {
                    if table[left_row][left_col] && table[bot_row][bot_col] {
                        square_count = square_count + 1;
                    }
                }
            }
        }

    }
    println!("{square_count}");
}


fn create_tree_list(table: &Vec<Vec<bool>>) -> Vec<[usize;2]> {
    let mut tree_list: Vec<[usize;2]> = Vec::new();
    for (rowi, row) in table.iter().enumerate() {
        for (coli, tree) in row.iter().enumerate() {
            if *tree {
                tree_list.push([rowi,coli]);
            }
        }
    }
    tree_list
}


fn create_tree_table(input: &String) -> Vec<Vec<bool>> {
    let lines: Vec<String> = input.lines().map(String::from).collect();
    let mut table: Vec<Vec<bool>> = Vec::new();
    for line in lines {
        let row: Vec<bool> = line.chars().map(|x| x == '#').collect();
        table.push(row);
    }
    table
}

fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
