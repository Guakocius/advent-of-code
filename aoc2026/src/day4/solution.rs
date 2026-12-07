use crate::utils::parse_file_into_string_vec;
use std::collections::HashMap;

fn count_letters_and_question_marks(barcode: &str) -> (usize, usize) {
    (
        barcode.chars().filter(|c| *c != '?').count(),
        barcode.chars().filter(|c| *c == '?').count(),
    )
}

fn get_min_required_instructions(barcode: &str) -> usize {
    let (letters, question_marks) = count_letters_and_question_marks(barcode);
    let mut barcode_vec = barcode.chars().collect::<Vec<char>>();
    barcode_vec.dedup();

    let (letters_dedup, _) =
        count_letters_and_question_marks(&barcode_vec.iter().collect::<String>());

    if letters_dedup > 1 { letters_dedup } else { 1 }
}
pub fn solution1() {
    println!("Day 4 Solution 1:");
    let fp = "./src/day4/input.txt";

    let barcodes = parse_file_into_string_vec(fp).unwrap_or_default();

    println!(
        "min required instructions: {}",
        get_min_required_instructions(&barcodes[9])
    );
}
