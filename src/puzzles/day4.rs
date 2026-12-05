use std::collections::HashMap;

pub fn solve1(data: &str) -> usize {
    let res = data
        .lines()
        .map(|l| l.trim())
        .map(|barcode| {
            let mut mask = HashMap::new();
            let instruction_length = 'scan: {
                'len: for mask_length in 1..barcode.len() {
                    mask.clear();
                    for (idx, c) in barcode.char_indices() {
                        if c != '?'
                            && let Some(prev) = mask.insert(idx % mask_length, c)
                            && prev != c
                        {
                            continue 'len;
                        }
                    }
                    break 'scan mask_length;
                }
                barcode.len()
            };
            instruction_length
        })
        .sum();

    println!("Day 4 Part 1: {res}");
    res
}

pub fn solve2(data: &str) -> usize {
    let barcode = data.trim().replace('\n', "");
    let mut mask = HashMap::new();
    let res = 'scan: {
        'len: for mask_length in 1..barcode.len() {
            mask.clear();
            for (idx, c) in barcode.char_indices() {
                if c != '?'
                    && let Some(prev) = mask.insert(idx % mask_length, c)
                    && prev != c
                {
                    continue 'len;
                }
            }
            break 'scan mask_length;
        }
        barcode.len()
    };

    println!("Day 4 Part 2: {res}");
    res
}

#[test]
fn test_example() {
    let data1 = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    let data2 = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    assert_eq!(solve1(data1), 16);
    assert_eq!(solve2(data2), 16);
}
