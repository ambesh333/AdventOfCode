use std::collections::HashMap;
use std::fs;

fn map_freq(x: &str) -> HashMap<u64, usize> {
    let mut freq = HashMap::new();

    for token in x.split_whitespace() {
        let num: u64 = token.parse().expect("Not a valid number");
        *freq.entry(num).or_insert(0) += 1;
    }

    freq
}

fn main() {
    let contents = fs::read_to_string("input.txt")
        .expect("Should have been able to read this file");

    let map = map_freq(&contents);

    let mut sorted_entries: Vec<(&u64, &usize)> = map.iter().collect();
    sorted_entries.sort_by(|a, b| b.1.cmp(a.1));

    let mut top_3_prod: u64 = 1;

    for (num, _count) in sorted_entries.iter().take(3) {
        top_3_prod *= **num;
    }

    println!("{}", top_3_prod);

    let mut last_3_prod : u64 = 1;

    for (num, _count) in sorted_entries.iter().rev().take(3) {
        last_3_prod *= **num;
    }

    println!("{}", last_3_prod);
}