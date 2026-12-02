pub fn solve1(data: &str) -> u32 {
    let mut waypoints = "roygbv".chars().cycle().peekable();
    let res = data
        .chars()
        .take_while(|c| c.is_alphabetic())
        .fold(0, |mut acc, c| {
            while let Some(_) = waypoints.next()
                && waypoints.peek().is_some_and(|&w| w != c)
            {
                acc += 1;
            }
            acc + 1
        });
    println!("Day 2 Part 1: {res}");
    res
}

use std::collections::BTreeMap;

pub fn solve2(data: &str) -> u16 {
    let program = data
        .chars()
        .take_while(|c| c.is_alphabetic())
        .map(|c| match c {
            'r' => (0, 0),
            'o' => (1, 5),
            'y' => (1, 4),
            'g' => (1, 3),
            'b' => (1, 2),
            'v' => (1, 1),
            _ => unreachable!(),
        });
    let freqs: BTreeMap<(u8, u8), u16> = program.fold(BTreeMap::new(), |mut acc, c| {
        *acc.entry(c).or_default() += 1;
        acc
    });
    let (_, res) = freqs.into_iter().fold((0, 0), |(prev, sum), ((_, k), f)| {
        // println!(
        //     "On char {k}, with {f} left.  Next best is ({}) away",
        //     k - prev
        // );
        (k, sum + f * 6 - (k - prev) as u16)
    });
    println!("Day 2 Part 2: {res}");
    res
}

#[test]
fn test_example() {
    let case0 = "obbvb";
    let case1 = "roygbv";
    let case2 = "vbgyor";
    let case3 = "vvvvvv";

    let case4 = "rybryb";
    let case5 = "vrvbvg";
    let case6 = "groovyyoyo";
    let case7 = "roygbvroygbvroygbv";

    assert_eq!(solve1(case0), 16);
    assert_eq!(solve1(case1), 11);
    assert_eq!(solve1(case2), 30);
    assert_eq!(solve1(case3), 35);

    assert_eq!(solve2(case4), 32);
    assert_eq!(solve2(case5), 33);
    assert_eq!(solve2(case6), 55);
    assert_eq!(solve2(case7), 103);
}
