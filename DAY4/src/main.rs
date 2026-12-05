use std::fs;

fn min_instructions(line: &str) -> u64 {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    for width in 1..=n {
        let mut slots: Vec<Option<char>> = vec![None; width];
        let mut ok = true;

        for i in 0..n {
            let ch = chars[i];
            if ch == '?' {
                continue; 
            }

            let col = i % width; 
            match slots[col] {
                None => slots[col] = Some(ch),
                Some(existing) => {
                    if existing != ch {
                        ok = false; 
                        break;
                    }
                }
            }
        }

        if ok {
            return width as u64;
        }
    }
    1
}

fn part_1(input: &str) -> u64 {
    let mut total: u64 = 0;
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        total += min_instructions(line);
    }
    total
}

fn main() {
    let input = fs::read_to_string("input.txt")
                    .expect("Input is wrong");

    let output_1: u64 = part_1(&input);
    println!("{}", output_1);

    let output_2: u64 = part_2(&input);
    println!("{}", output_2);
}

fn part_2(input: &str) -> u64 {

    let mut barcode = String::new();
    for line in input.lines() {
        barcode.push_str(line);
    }

    min_instructions(&barcode)
}