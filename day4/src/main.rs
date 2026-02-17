use rayon::prelude::*;
use std::fs;

fn main() {
    let contents = fs::read_to_string("input.txt").expect("aici ii");

    let mut map = contents
        .lines()
        .map(|line| line.chars().map(|it| it == '@').collect::<Vec<bool>>())
        .collect::<Vec<Vec<bool>>>();

    let mut changes = 0;

    loop {
        let pos = map
            .par_iter()
            .enumerate()
            .map(|(x, line)| {
                line.par_iter()
                    .enumerate()
                    .filter_map(|(y, roll)| {
                        if *roll {
                            if is_reachable(x, y, &map) {
                                Some((x, y))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<(usize, usize)>>()
            })
            .flatten_iter()
            .collect::<Vec<(usize, usize)>>();

        if pos.is_empty() {
            break;
        }

        changes += pos.len();

        for it in &pos {
            map[it.0][it.1] = false;
        }
    }
    println!("{changes:?}");
}

fn is_reachable(x: usize, y: usize, map: &[impl AsRef<[bool]>]) -> bool {
    let height = map.len();
    if height == 0 {
        return true;
    }

    let width = map[0].as_ref().len();

    let row_start = x.saturating_sub(1);
    let row_end = (x + 1).min(height - 1);

    let col_start = y.saturating_sub(1);
    let col_end = (y + 1).min(width - 1);

    let mut count = 0;
    (row_start..=row_end).for_each(|nx| {
        let row = map[nx].as_ref();
        (col_start..=col_end).for_each(|ny| {
            if row[ny] {
                count += 1;
            }
        });
    });

    count <= 4
}
