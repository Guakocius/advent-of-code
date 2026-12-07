use std::fs::read_to_string;

pub fn parse_file_into_string_vec(fp: &str) -> Result<Vec<String>, String> {
    Ok(read_to_string(fp)
        .unwrap()
        .lines()
        .map(String::from)
        .collect())
}

pub fn parse_file_into_string(fp: &str) -> Result<String, String> {
    Ok(read_to_string(fp).unwrap())
}

pub fn multiply_vec_values(v: Vec<i32>) -> i32 {
    v.into_iter().product()
}
