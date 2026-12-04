use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs;
use std::time::Instant;

fn solution_first_star() {
    let start = Instant::now();
    let content = fs::read_to_string("./src/day_01.txt").expect("Failed to read file");

    // Purify the content by trimming lines and keeping only valid i32 numbers
    let numbers = content.lines().filter_map(|line| line.trim().parse::<i32>().ok());

    let mut map: HashMap<i32, i64> = HashMap::new();
    for num in numbers {
        *map.entry(num).or_default() += 1;
    }

    let mut heap: BinaryHeap<Reverse<(i64, i32)>> = BinaryHeap::new();
    for (&id, &count) in &map {
        // Push the count and id as a tuple into the heap, wrapped in Reverse to create a min-heap because we need to record the top 3 counts.
        heap.push(Reverse((count, id)));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    // The heap now contains the top 3 counts and their corresponding ids.
    // Product is initialized to 1 because we are multiplying the ids of the top 3 counts.
    let mut product: i64 = 1;
    while let Some(Reverse((_, id))) = heap.pop() {
        product *= id as i64;
    }

    println!("Solution day 1 for the #1 star: {} found in {:?}", product, start.elapsed());
}

fn solution_second_star() {
    let start = Instant::now();
    let content = fs::read_to_string("./src/day_01.txt").expect("Failed to read file");

    // Purify the content by trimming lines and keeping only valid i32 numbers
    let numbers = content.lines().filter_map(|line| line.trim().parse::<i32>().ok());

    let mut map: HashMap<i32, i64> = HashMap::new();
    for num in numbers {
        *map.entry(num).or_default() += 1;
    }

    let mut heap: BinaryHeap<(i64, i32)> = BinaryHeap::new();
    for (&id, &count) in &map {
        // Push the count and id as a tuple into the heap, this time not wrapped in Reverse since we need Max-heap to record the smallest 3 counts.
        heap.push((count, id));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    // The heap now contains the smallest 3 counts and their corresponding ids.
    // Product is initialized to 1 because we are multiplying the ids of the smallest 3 counts.
    let mut product: i64 = 1;
    while let Some((_, id)) = heap.pop() {
        product *= id as i64;
    }

    println!("Solution day 1 for the #2 star: {} found in {:?}", product, start.elapsed());
}

pub fn solve_day1() {
    solution_first_star();
    solution_second_star();
}