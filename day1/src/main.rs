use std::io::{BufRead, BufReader};

fn part1() {
    let file = std::fs::File::open("../input.txt").unwrap();
    let reader = BufReader::new(file);

    let mut current: i16 = 50;
    let mut counter = 0;

    let mut tmp = reader.lines();
    while let Some(Ok(line)) = tmp.next() {
        let num: i16 = (line[1..].parse::<u64>().unwrap() % 100) as i16;

        current += if let Some(_) = line.find("L") {
            -num
        } else {
            num
        };

        if current > 99 {
            current = current - 100
        }
        if current < 0 {
            current = 100 + current
        }

        if current == 0 {
            counter += 1
        }
    }
    println!("{counter:?}");
}

fn part2() {
    let file = std::fs::File::open("../input.txt").unwrap();
    let reader = BufReader::new(file);

    let mut current: i16 = 50;
    let mut counter = 0;

    let mut tmp = reader.lines();
    while let Some(Ok(line)) = tmp.next() {
        let number = line[1..].parse::<u64>().unwrap();
        let jumps: u64 = number / 100;
        let num: i16 = (number % 100) as i16;

        if number == 0 {
            continue;
        }

        current += if let Some(_) = line.find("L") {
            if current == 0 {
                counter -= 1
            }
            -num
        } else {
            num
        };

        match current {
            100.. => {
                current = current - 100;
                counter += 1;
            }
            ..0 => {
                current = 100 + current;
                counter += 1;
            }
            0 => counter += 1,
            _ => (),
        }

        counter += jumps;
    }
    println!("{counter:?}");
}

fn main() {
    part1();
    part2();
}
