use std::{fs, println, todo};
use std::time::Instant;

fn solution_first_star() {
    let start = Instant::now();
    let content = fs::read_to_string("./src/day_03.txt").expect("Failed to read file");

    // Convert the text file into a 2D vector of characters, filtering out empty lines and trimming whitespace
    let matrix: Vec<Vec<char>> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    // Get the number of rows in the matrix and initialize a sum variable to count the number of squares found
    let rows = matrix.len();
    let mut sum = 0;

    for (i, row) in matrix.iter().enumerate() {
        // Get the number of columns in the row
        let cols = row.len();

        for (j, &cell) in row.iter().enumerate() {
            if cell != '#' {
                continue;
            }

            // Max distance we can go down and right without going out of bounds
            let max_distance = (rows - 1 - i).min(cols - 1 - j);

            // Check for squares of size 1 to max_distance, starting from the current cell (i, j)
            for d in 1..=max_distance {
                let down = matrix[i + d][j] == '#';
                let right = matrix[i][j + d] == '#';
                let diag = matrix[i + d][j + d] == '#';

                if down && right && diag {
                    sum += 1;
                }
            }
        }
    }

    println!(
        "Solution day 3 for the #1 star: {} found in {:?}",
        sum,
        start.elapsed()
    );
}

fn solution_second_star() {
    let start = Instant::now();
    let content = fs::read_to_string("./src/day_03.txt").expect("Failed to read file");

    // Convert the text file into a 2D vector of characters, filtering out empty lines and trimming whitespace
    let matrix: Vec<Vec<char>> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    todo!("Implement the second star solution for day 3 (rotated squares).");

    println!(
        "Solution day 3 for the #2 star: {} found in {:?}",
        0,
        start.elapsed()
    );
}

pub fn solve_day3() {
    solution_first_star();
    solution_second_star();
}