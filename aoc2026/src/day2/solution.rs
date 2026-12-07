use crate::utils::parse_file_into_string;
use std::cmp::Ordering;

fn count_program_travel_path(mut program: String) -> i32 {
    let pattern = "roygbv";
    let mut pattern_idx = 0;
    let mut distance = 0;

    for _ in 0..program.len() {
        let program_idx = pattern
            .find(&program.chars().next().unwrap().to_string())
            .unwrap() as i32;
        let add = match pattern_idx.cmp(&program_idx) {
            Ordering::Less => program_idx - pattern_idx,
            Ordering::Equal => 6,
            Ordering::Greater => program_idx - pattern_idx + 6,
        };
        distance += add;
        pattern_idx = program_idx;

        program.remove(0);
    }
    distance
}

fn count_program_furthest_path(mut program: String) -> i32 {
    let pattern = "roygbv";
    let mut pattern_idx = 0;
    let mut distance = 0;

    for _ in 0..program.len() {
        let program_idx = pattern
            .find(&program.chars().next().unwrap().to_string())
            .unwrap() as i32;
        let add = match pattern_idx.cmp(&program_idx) {
            Ordering::Less => program_idx - pattern_idx,
            Ordering::Equal => 6,
            Ordering::Greater => program_idx + 6,
        };
        distance += add;
        pattern_idx = program_idx;

        program.remove(0);
    }
    distance
}

pub fn solution1() {
    println!(
        "Day 2 Solution 1:\nPath distance: {}",
        count_program_travel_path(
            parse_file_into_string("src/day2/input.txt")
                .unwrap()
                .trim()
                .to_string()
        )
    );
}

pub fn solution2() {
    println!(
        "Day 2 Solution 2:\nFurthest path distance: {}",
        count_program_furthest_path(
            parse_file_into_string("src/day2/test2.txt")
                .unwrap()
                .trim()
                .to_string()
        )
    );
}
