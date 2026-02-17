use rayon::prelude::*;
use std::io::BufReader;

use rayon::iter::IntoParallelIterator;

fn main() {
    let file = std::fs::File::open("../input.txt").unwrap();
    let mut reader = BufReader::new(file);
    let mut contents = String::new();
    std::io::Read::read_to_string(&mut reader, &mut contents).unwrap();

    let mut sum: u128 = 0;

    for part in contents.split(',') {
        let mut iter = part.split('-');
        let (start, end) = (iter.next().unwrap(), iter.next().unwrap().trim());

        let (s, e): (u128, u128) = (start.parse().unwrap(), end.parse().unwrap());

        sum += (s..=e)
            .into_par_iter()
            .map(|x| {
                let digits = digit_count(x);
                let max_groups = digits / 2;

                if (1..=max_groups)
                    .into_par_iter()
                    .map(|group_size| {
                        if digits % group_size != 0 {
                            return 0;
                        }
                        let pow10 = 10u128.pow(group_size);

                        let mut num = x.clone();
                        let group = x % pow10;

                        while num > 0 {
                            if num % pow10 != group {
                                return 0;
                            }
                            num = num / pow10;
                        }

                        1
                    })
                    .sum::<u8>()
                    != 0
                {
                    x
                } else {
                    0
                }
            })
            .sum::<u128>();
    }
    println!("{sum}")
}

fn digit_count(mut x: u128) -> u32 {
    let mut counter = 0;
    while x > 0 {
        x /= 10;
        counter += 1;
    }
    counter
}
