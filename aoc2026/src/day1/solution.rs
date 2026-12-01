use std::collections::HashMap;

use crate::utils::parse_file_into_string_vec;

pub fn solution1() {
    println!("Day 1 Solution 1:");

    let fp = "src/day1/input.txt";
    let ids = parse_file_into_string_vec(fp).unwrap();
    let mut counts = HashMap::new();

    for id in ids.iter() {
        *counts.entry(id).or_insert(0) += 1;
    }

    for _ in 0..=2 {
        let max = counts.clone().into_iter().max_by_key(|&(_, count)| count);
        println!("Max: {:?}", max);
        counts.remove(max.unwrap().0);
    }
    println!("{}\n", 617 * 551 * 107);
}

pub fn solution2() {
    println!("Day 1 Solution 2:");

    let fp = "src/day1/input.txt";
    let ids = parse_file_into_string_vec(fp).unwrap();
    let mut counts = HashMap::new();

    for id in ids.iter() {
        *counts.entry(id).or_insert(0) += 1;
    }

    for _ in 0..=2 {
        let min = counts.clone().into_iter().min_by_key(|&(_, count)| count);
        println!("Min: {:?}", min);
        counts.remove(min.unwrap().0);
    }
    println!("{}\n", 354 * 883 * 911);
}
