use rayon::prelude::*;
use std::fs;

fn main() {
    let contents = fs::read_to_string("input.txt").expect("aici ii");

    let total: u128 = contents
        .par_lines()
        .map(|line| {
            let digits: Vec<u8> = line.bytes().map(|b| b - b'0').collect();

            let (mut highest, mut highest_pos) = (0u128, 0);
            for offset in (0..12).rev() {
                let digits_to_search = &digits[highest_pos..digits.len() - offset];

                for i in (0..=9).rev() {
                    if let Some(it) = digits_to_search.iter().position(|it| *it == i) {
                        (highest, highest_pos) =
                            (highest * 10 + u128::from(i), highest_pos + it + 1);
                        break;
                    }
                }
            }

            highest
        })
        .sum();

    println!("{total}");
}
