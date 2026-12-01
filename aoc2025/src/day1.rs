use crate::utils::read_lines;

pub fn solution() {
    task1();
}

fn task1() -> i32 {
    let file: Vec<String> = read_lines("src/year2025/input1.txt");
    let mut dial = 50;

    let mut rotations: i32 = file.into_iter().for_each(|x| {
        let prefix = x.chars().next();
        let number = &x[1..];

        match prefix {
            Some('L') => {
                dial -= number;
                if dial < 0 {
                    dial = (100 - dial);
                }
            }
            Some('R') => {
                dial += number;
                if dial >= 100 {
                    dial = (0 + number);
                }
            }
        }
    });

    println!("{:?}", file);
    0
}

fn task2() {}
