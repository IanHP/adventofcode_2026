use std;
use std::collections::HashMap;

fn main() {
    // Read in the file
    let path: String = "day1/input.txt".to_string();
    let input: String = read_file(&path);
    // create list with every input
    let values: Vec<String> = input.lines().map(String::from).collect();
    // create hashmap. Index --> count
    let mut index_count: HashMap<String, usize> = HashMap::new();
    for index in values {
        let new_size: usize = match index_count.get(&index) {
            Some(i) => *i + 1,
            None => 1,
        };
        index_count.insert(index, new_size);
    }
    // determine top 1,2,3 indicies with highest counts
    let mut worst: [usize; 3] = [0; 3];
    for index in [0,1,2] {
        let worst_val: String = lowest_count(&index_count);
        worst[index] = worst_val.parse().unwrap();
        index_count.remove(&worst_val);
    }
    // multiply
    let mut base = 1;
    for val in worst {
        base = base * val;
    }

    println!("{base}");
}


fn lowest_count(index_count: &HashMap<String, usize>) -> String {
    let mut worst: String = "".to_string();
    let mut min: usize = 1000000;
    for (index, val) in index_count {
        if val < &min {
            min = val.clone();
            worst = index.clone();
        }
    }
    worst
}


fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
