use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn solve1(data: &str) -> u32 {
    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    let mut freq: HashMap<u32, u32> = HashMap::new();

    for num in data.lines().flat_map(|n| n.parse()) {
        *freq.entry(num).or_default() += 1;
    }
    for (n, f) in freq {
        heap.push(Reverse((f, n)));
        if heap.len() > 3 {
            heap.pop();
        }
    }
    let res = heap.into_iter().map(|Reverse((_, n))| n).product();
    println!("Day 1 Part 1: {res}");
    res
}

pub fn solve2(data: &str) -> u32 {
    let mut heap: BinaryHeap<(u32, u32)> = BinaryHeap::new();
    let mut freq: HashMap<u32, u32> = HashMap::new();

    for num in data.lines().flat_map(|n| n.parse()) {
        *freq.entry(num).or_default() += 1;
    }
    for (n, f) in freq {
        heap.push((f, n));
        if heap.len() > 3 {
            heap.pop();
        }
    }
    let res = heap.into_iter().map(|(_, n)| n).product();
    println!("Day 1 Part 2: {res}");
    res
}

#[test]
fn test_example() {
    let data = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    assert_eq!(solve1(data), 186276);
    assert_eq!(solve2(data), 193050);
}
