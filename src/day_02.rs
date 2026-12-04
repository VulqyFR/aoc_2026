use std::println;
use std::fs;
use std::time::Instant;

fn solution_first_star() {
    let start = Instant::now();

    let content = fs::read_to_string("./src/day_02.txt")
        .expect("Failed to read file");

    let mut current_position: i32 = 0;
    let mut sum = 0;

    for c in content
        .chars()
        .filter(|&ch| matches!(ch, 'r' | 'o' | 'y' | 'g' | 'b' | 'v'))
    {
        let next_position = position(c);

        // Calculate the number of moves needed to go from current_position to next_position in a circular manner (mod 6).
        // Found this after asking AI if there was a better way to write the solution it avoids the need for a match statement and is way more efficient ~3.5x faster.
        let moves = (next_position - current_position).rem_euclid(6);

        sum += if moves == 0 { 6 } else { moves };

        current_position = next_position;
    }

    println!(
        "Solution day 2 for the #1 star: {} found in {:?}",
        sum,
        start.elapsed()
    );
}

fn solution_second_star() {
    let start = Instant::now();

    let content = fs::read_to_string("./src/day_02.txt")
        .expect("Failed to read file");

    let mut counts = [0 as usize; 6];
    let mut remaining = 0 as usize;

    // Count the occurrences of each color and the total number of valid characters and store them in the counts array and remaining variable respectively.
    // The counts array is indexed based on the position of the color in the circular arrangement (r=0, o=1, y=2, g=3, b=4, v=5).
    for c in content
        .chars()
        .filter(|&ch| matches!(ch, 'r' | 'o' | 'y' | 'g' | 'b' | 'v'))
    {
        let idx = position(c) as usize;
        counts[idx] += 1;
        remaining += 1;
    }

    let mut sum = 0;
    let mut current_position= 0 as usize;

    // While there are still remaining characters to process, find the next color to move to based on the current position and the counts of each color.
    while remaining > 0 {
        // If the current position has a color to process, decrement its count and add 6 to the sum (since moving to the same color takes 6 moves).
        if counts[current_position] > 0 {
            counts[current_position] -= 1;
            remaining -= 1;
            sum += 6;
            continue;
        }

        let mut best_moves = 0;
        let mut best_idx = 0 as usize;

        for next in 0..6 {
            if counts[next] > 0 {
                // Calculate the number of moves needed to go from current_position to next in a circular manner (mod 6).
                let moves = (next as i32 - current_position as i32).rem_euclid(6);

                if moves > best_moves {
                    best_moves = moves;
                    best_idx = next;
                }
            }
        }

        // Move to the best next color found, decrement its count, and add the number of moves to the sum.
        counts[best_idx] -= 1;
        remaining -= 1;
        sum += best_moves;
        current_position = best_idx as usize;
    }

    println!(
        "Solution day 2 for the #2 star: {} found in {:?}",
        sum,
        start.elapsed()
    );
}

pub fn solve_day2() {
    solution_first_star();
    solution_second_star();
}

// Helper functions 
fn position(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(), // This should never happen due to the filtering in the main function
    }
}
