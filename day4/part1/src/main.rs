use std::collections::HashMap;


fn main() {
    // read in the file 
    let input: String = read_file(&"day4/test.txt".to_string());
    // split on line
    let barcodes: Vec<String> = input.lines().map(String::from).collect();
    // for each line
    for barcode in barcodes{
        // get length of line
        let bar_list: Vec<char> = barcode.chars().collect();
        let length: usize = bar_list.len();
        // dict1: each color, vec2: each instance of color, vec3: length --> where it must be located
        let mut colors: HashMap<char, Vec<Vec<usize>>> = HashMap::new();
        // for each character: 
        for (index, rbg) in bar_list.iter().enumerate() {
            // create the location allowed based on length
            let allowed_loc: Vec<usize> = Vec::new();


            // add into hashmap
        }
        // create potential code vector and max position

        // Go through each potential length
            // go through each color
                // go through each instance of color
                    // check of position open. If it is, go to next length
                    
                    // else add color to each position. Hold max pos
            // if all colors added in, return max pos.
    }
    println!("Hello, world!");
}



fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
