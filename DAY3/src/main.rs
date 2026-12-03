use std::fs;

fn parse_grid(input: &str) -> Vec<Vec<bool>> {
    let mut grid: Vec<Vec<bool>> = Vec::new();

    for line in input.lines() {
        let mut row: Vec<bool> = Vec::new();
        for ch in line.chars() {
            row.push(ch == '#');
        }
        grid.push(row);
    }
    grid
}

fn part_1(input: &str) -> u64 {
    let grid = parse_grid(input);
    let rows = grid.len();
    let cols = grid[0].len();

    let mut count: u64 = 0;

    for r in 0..rows {
        let mut trees: Vec<usize> = Vec::new();
        for c in 0..cols {
            if grid[r][c] {
                trees.push(c);
            }
        }

        for i in 0..trees.len() {
            for j in (i + 1)..trees.len() {
                let c1 = trees[i];
                let c2 = trees[j];
                let k = c2 - c1;
                let r2 = r + k;

                if r2 >= rows {
                    break;
                }

                if grid[r2][c1] && grid[r2][c2] {
                    count += 1;
                }
            }
        }
    }
    count
}

fn is_tree(grid: &Vec<Vec<bool>>, r: i64, c: i64) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    let r = r as usize;
    let c = c as usize;
    r < grid.len() && c < grid[r].len() && grid[r][c]
}

fn part_2(input: &str) -> u64 {
    let grid = parse_grid(input);

    let mut trees: Vec<(i64, i64)> = Vec::new();
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if grid[r][c] {
                trees.push((r as i64, c as i64));
            }
        }
    }

    let mut count: u64 = 0;

    for &(pr, pc) in &trees {
        for &(qr, qc) in &trees {
            let a = qc - pc; 
            let b = qr - pr; 

            if a > 0 && b >= 0 {
                if is_tree(&grid, pr + b + a, pc + a - b) && is_tree(&grid, pr + a, pc - b) {
                    count += 1;
                }
            }
        }
    }
    count
}


fn main() {
    let input = fs::read_to_string("input.txt")
                    .expect("Input is wrong");

    let output_1: u64 = part_1(&input);
    println!("{}", output_1);

    let output_2: u64 = part_2(&input);
    println!("{}", output_2);
}