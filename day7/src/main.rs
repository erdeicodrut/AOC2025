fn part1() {
    let contents = std::fs::read_to_string("input.txt").expect("aici ii");

    let mut map = contents
        .lines()
        .map(|line| {
            line.chars()
                .map(|it| {
                    if it == 'S' {
                        return 1;
                    }
                    if it == '^' { -1 } else { 0 }
                })
                .collect::<Vec<i128>>()
        })
        .collect::<Vec<Vec<i128>>>();

    for x in 1..map.len() {
        for y in 0..map[0].len() {
            if map[x - 1][y] > 0 {
                if map[x][y] == -1 {
                    map[x][y - 1] = 1;
                    map[x][y + 1] = 1;
                } else {
                    map[x][y] = 1;
                }
            }
        }
    }

    let mut splits = 0;
    for x in 1..map.len() {
        for y in 0..map[0].len() {
            if map[x][y] == -1 && map[x - 1][y] == 1 {
                splits += 1;
            }
        }
    }

    println!("{splits}");
}

fn part2() {
    let contents = std::fs::read_to_string("input.txt").expect("aici ii");

    let mut map = contents
        .lines()
        .map(|line| {
            line.chars()
                .map(|it| {
                    if it == 'S' {
                        return 1;
                    }
                    if it == '^' { -1 } else { 0 }
                })
                .collect::<Vec<i128>>()
        })
        .collect::<Vec<Vec<i128>>>();

    for x in 1..map.len() {
        for y in 0..map[0].len() {
            if map[x - 1][y] > 0 {
                if map[x][y] == -1 {
                    map[x][y - 1] += map[x - 1][y];
                    map[x][y + 1] += map[x - 1][y];
                } else {
                    map[x][y] += map[x - 1][y];
                }
            }
        }
    }

    println!("{}", map.last().expect("").iter().sum::<i128>());
}

fn main() {
    part1();
    part2();
}
