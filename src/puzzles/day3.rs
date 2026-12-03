use itertools::Itertools;

pub fn solve1(data: &str) -> u32 {
    let forest: Vec<Vec<char>> = data.lines().map(|line| line.chars().collect()).collect();

    let (rows, cols) = (forest.len(), forest[0].len());
    let mut res = 0;
    for r in 0..rows - 1 {
        for c in 0..cols - 1 {
            if forest[r][c] != '#' {
                continue;
            };
            for cc in (c + 1)..cols {
                if forest[r][cc] != '#' {
                    continue;
                }
                let bottom = r + cc - c;
                if bottom >= rows {
                    continue;
                }
                if forest[bottom][c] != '#' || forest[bottom][cc] != '#' {
                    continue;
                }
                res += 1;
            }
        }
    }
    println!("Day 3 Part 1: {res}");
    res
}

use std::collections::HashSet;

pub fn solve2(data: &str) -> usize {
    // Signed coordinates so computed corners can go off-grid (negative) safely.
    let trees: Vec<(i64, i64)> = data
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(col, _)| (row as i64, col as i64))
        })
        .collect();
    let tree_set: HashSet<(i64, i64)> = trees.iter().copied().collect();

    // Treat each unordered pair of trees as one side of a square. There are two
    // squares on that side (one on each side of it); count each one whose other
    // two corners are also trees. Every square has 4 sides, so it gets found
    // exactly 4 times.
    let mut found = 0;
    for [&(r1, c1), &(r2, c2)] in trees.iter().array_combinations() {
        let (dr, dc) = (r2 - r1, c2 - c1);
        for (pr, pc) in [(dc, -dr), (-dc, dr)] {
            if tree_set.contains(&(r1 + pr, c1 + pc)) && tree_set.contains(&(r2 + pr, c2 + pc)) {
                found += 1;
            }
        }
    }
    let res = found / 4;
    println!("Day 3 Part 2: {res}");
    res
}

#[test]
fn test_example() {
    let case1 = "#...#
.....
.....
.....
#...#";

    let case2 = "#.###
.##.#
##.##
.#.#.
.##.#";

    assert_eq!(solve1(case1), 1);
    assert_eq!(solve1(case2), 1);
}

#[test]
fn test_part2() {
    // Axis-aligned square.
    assert_eq!(solve2("#...#\n.....\n.....\n.....\n#...#"), 1);
    // Rotated (diamond) square.
    assert_eq!(solve2(".#.\n#.#\n.#."), 1);
    // 2x2 block: one square.
    assert_eq!(solve2("##\n##"), 1);
    // 3x3 full grid: 4 unit + 1 big + 1 tilted = 6.
    assert_eq!(solve2("###\n###\n###"), 6);
    // Non-square rectangles don't count.
    assert_eq!(solve2("#..#\n....\n#..#"), 0);
    assert_eq!(solve2("#...#\n.....\n#...#"), 0);
}
