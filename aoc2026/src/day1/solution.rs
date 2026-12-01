use std::collections::HashMap;

use crate::utils::{multiply_vec_values, parse_file_into_string_vec};

pub fn solution1() {
    println!("Day 1 Solution 1:");

    let fp = "src/day1/input.txt";
    let ids = parse_file_into_string_vec(fp).unwrap();
    let mut counts = HashMap::new();

    for id in ids.iter() {
        *counts.entry(id).or_insert(0) += 1;
    }

    println!(
        "{}",
        multiply_vec_values(
            (0..=2)
                .into_iter()
                .map(|_| {
                    {
                        counts.remove_entry(
                            counts
                                .clone()
                                .into_iter()
                                .max_by_key(|&(_, count)| count)
                                .unwrap()
                                .0,
                        )
                    }
                    .unwrap()
                    .0
                    .parse()
                    .unwrap()
                })
                .collect::<Vec<i32>>()
        )
    );
}

pub fn solution2() {
    println!("Day 1 Solution 2:");

    let fp = "src/day1/input.txt";
    let ids = parse_file_into_string_vec(fp).unwrap();
    let mut counts = HashMap::new();

    for id in ids.iter() {
        *counts.entry(id).or_insert(0) += 1;
    }

    println!(
        "{}",
        multiply_vec_values(
            (0..=2)
                .into_iter()
                .map(|_| {
                    {
                        counts.remove_entry(
                            counts
                                .clone()
                                .into_iter()
                                .min_by_key(|&(_, count)| count)
                                .unwrap()
                                .0,
                        )
                    }
                    .unwrap()
                    .0
                    .parse()
                    .unwrap()
                })
                .collect::<Vec<i32>>()
        )
    );
}
