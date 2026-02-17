use rayon::prelude::*;
use std::fs;

fn part1() {
    let contents = fs::read_to_string("input.txt").expect("aici ii");

    let mut count: u128 = 0;

    let mut parts = contents.split("\n\n");

    let mut ranges = vec![];

    for line in parts.next().expect("").lines() {
        let mut iter = line.split('-');

        let (start, end) = (iter.next().expect(""), iter.next().expect("").trim());
        let (s, e): (u128, u128) = (start.parse().expect(""), end.parse().expect(""));

        ranges.push(s..=e);
    }

    for id_s in parts.next().expect("").lines() {
        let id: u128 = id_s.parse().expect("");
        if ranges.par_iter().any(|it| it.contains(&id)) {
            count += 1;
        }
    }

    println!("{count}");
}

fn part2() {
    let contents = fs::read_to_string("input.txt").expect("aici ii");

    let mut ranges: Vec<std::ops::RangeInclusive<u128>> = vec![];

    for line in contents.lines() {
        let mut iter = line.split('-');

        let (start, end) = (iter.next().expect(""), iter.next().expect("").trim());
        let (mut s, mut e): (u128, u128) = (start.parse().expect(""), end.parse().expect(""));

        loop {
            let mut to_remove = vec![];

            for (pos, range) in ranges.iter().enumerate() {
                if (s..=e).contains(range.start()) && (s..=e).contains(range.end()) {
                    to_remove.push(pos);
                    break;
                }
                if range.contains(&s) {
                    s = *range.start();
                    if e < *range.end() {
                        e = *range.end();
                    }
                    to_remove.push(pos);
                    break;
                }
                if range.contains(&e) {
                    e = *range.end();
                    if s > *range.start() {
                        s = *range.start();
                    }
                    to_remove.push(pos);
                    break;
                }
            }

            if to_remove.is_empty() {
                break;
            }

            for i in to_remove {
                ranges.remove(i);
            }
        }

        ranges.push(s..=e);
    }

    let sum = ranges.iter().map(|e| e.end() - e.start() + 1).sum::<u128>();

    println!("{sum:?}");
}

fn main() {
    part2();
}
