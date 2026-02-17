use std::fs;

fn part1() {
    let binding = fs::read_to_string("input.txt").expect("aici ii");
    let lines: Vec<&str> = binding.lines().collect();
    let mut sheet = vec![];

    for line in &lines[..lines.len() - 1] {
        sheet.push(
            line.split_whitespace()
                .map(|it| it.parse::<i128>().expect("ce a fi amu"))
                .collect::<Vec<i128>>(),
        );
    }

    let ops = lines[lines.len() - 1]
        .split_whitespace()
        .map(|e| e == "*")
        .collect::<Vec<bool>>();

    let mut results = vec![0; ops.len()];
    for (index, mul) in ops.iter().enumerate() {
        if *mul {
            results[index] = 1;
        }
    }

    for line in sheet {
        for (index, num) in line.iter().enumerate() {
            results[index] = if ops[index] {
                results[index] * *num
            } else {
                results[index] + *num
            }
        }
    }

    let sum = results.iter().sum::<i128>();

    println!("{sum:?}");
}

fn part2() {
    let binding = fs::read_to_string("input.txt").expect("aici ii");
    let lines: Vec<&str> = binding.lines().collect();
    let mut sheet = vec![];

    let ops = lines[lines.len() - 1]
        .split_whitespace()
        .map(|e| e == "*")
        .collect::<Vec<bool>>();

    for line in &lines[..lines.len() - 1] {
        sheet.push(line.chars().collect::<Vec<char>>());
    }

    let mut sheet_r: Vec<Vec<char>> = vec![vec![' '; sheet.len()]; sheet[0].len()];
    for (i, line) in sheet.iter().enumerate() {
        for (j, _) in line.iter().enumerate() {
            sheet_r[j][i] = sheet[i][j];
        }
    }

    let mut sum = 0;
    let mut index = 0;
    let mut result = u128::from(ops[index]);
    for line in sheet_r.iter().map(|e| e.iter().collect::<String>()) {
        if line.trim() == "" {
            sum += result;
            index += 1;
            result = u128::from(ops[index]);
            continue;
        }

        let num = line.replace(' ', "").parse::<u128>().expect("");
        result = if ops[index] {
            result * num
        } else {
            result + num
        }
    }
    sum += result;

    println!("{sum:?}");
}

fn main() {
    part2();
}
