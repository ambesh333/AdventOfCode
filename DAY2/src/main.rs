use std::fs;
use std::collections::HashMap;

fn part_1(input : &str) -> u64{
    let mut distance = 0;
    let pattern = ['r','o','y','g','b','v'];
    let mut counter = 0;

    for i in input.chars() {
        loop {
            if counter < 5{
                counter+= 1;
            }
            else{
                counter = 0;
            }
            distance += 1;
            if pattern[counter] == i { break; }
        }
    }
    distance
}



fn main() {
    let input = fs::read_to_string("input.txt")
                    .expect("Input is wrong");

    let output_1: u64 = part_1(&input);
    println!("{}", output_1);

    let output_2: u64 = part_2(&input);
    println!("{}", output_2);
}




fn part_2(_input : &str) -> u64{
    let mut freq : HashMap<char,u64> = HashMap::new();

    for ch in _input.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }

    let mut sum: u64 = 0;

    let first_element = 'r';

    for (ch,f) in &freq {
        if *ch == first_element {
            sum = sum + 6*f
        }else{
            sum = sum + 5 + 6*(f-1)
        }
    }

    let mut missing = 0;
    for c in ['v','b','g','y','o'] {
        if freq.contains_key(&c) {
            sum = sum - missing;
            missing = 0;
        } else {
            missing += 1;
        }
    }
    sum
}