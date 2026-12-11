

fn main() {
    // read in file
    let input: String = read_file(&"day3/test.txt".to_string());
    // create table (constant time tree searcher)
    let table = create_tree_table(&input);
    // create list of each tree position
    let tree_list = create_tree_list(&table);
    // size of box
    let last_row = table.len() - 1;
    let last_col = table[0].len() - 1;
    // go through each tree
    let mut square_count = 0;
    for [row_init, col_init] in tree_list.iter() {
        // check each possible square (expanding right/down) until side reaches bottom
        let max_size: usize = if last_row - row_init < last_col - col_init {
            last_row - row_init
        } else {
            last_col - col_init
        };
        for size in 1..=max_size {
            // check each possible rotation
            for rotate in 0..size {
                // if out of bounds
                if rotate > *col_init || 2*rotate > size+col_init {
                    continue;
                }
                // if trees at each corner, add 1
                square_count = if table[row_init+size][col_init+size-2*rotate] && table[row_init+size-rotate][col_init-rotate] && table[row_init+rotate][col_init+size-rotate] {
                    square_count + 1
                } else {
                    square_count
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
