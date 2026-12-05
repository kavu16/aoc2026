use std::collections::{HashSet, VecDeque};

use itertools::{Itertools, repeat_n};

pub struct Microwave {
    display: u32,
}

impl Microwave {
    fn new() -> Self {
        Self { display: 0 }
    }

    fn enter(&self) -> u32 {
        self.display
    }

    fn display_check(&self, res: u32) -> u32 {
        if res / 1000 >= 10 { self.display } else { res }
    }

    pub fn append<const N: u32>(&mut self) {
        let result = self.display * 10 + N;
        self.display = self.display_check(result);
    }

    pub fn multiply<const N: u32>(&mut self) {
        let result = self.display * N;
        self.display = self.display_check(result);
    }

    pub fn divide<const N: u32>(&mut self) {
        let result = self.display / N;
        self.display = self.display_check(result);
    }

    pub fn replace<const A: u32, const B: u32>(&mut self) {
        let display_string = &self.display.to_string();
        let result = display_string
            .replace(&A.to_string(), &B.to_string())
            .parse::<u32>()
            .unwrap();
        self.display = self.display_check(result);
    }

    pub fn octal(&mut self) {
        let result = format!("{:o}", self.display).parse::<u32>().unwrap();
        self.display = self.display_check(result);
    }

    pub fn bksp(&mut self) {
        let result = self.display / 10;
        self.display = self.display_check(result);
    }

    fn clear(&mut self) {
        self.display = 0;
    }

    fn set(&mut self, entry: u32) {
        self.display = entry;
    }
}

pub fn solve1(buttons: &Vec<fn(&mut Microwave)>) -> u32 {
    let mut my_microwave = Microwave::new();

    let button_iter = buttons.iter();
    let res = repeat_n(button_iter, 3)
        .multi_cartesian_product()
        .fold(HashSet::new(), |mut nums, press| {
            my_microwave.clear();
            press[0](&mut my_microwave);
            nums.insert(my_microwave.enter());
            press[1](&mut my_microwave);
            nums.insert(my_microwave.enter());
            press[2](&mut my_microwave);
            nums.insert(my_microwave.enter());
            nums
        })
        .into_iter()
        .sum();

    println!("Day 5 Part 1: {res}");
    res
}

pub fn solve2(buttons: &Vec<fn(&mut Microwave)>) -> u32 {
    let mut my_microwave = Microwave::new();
    let mut results = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);
    while let Some(display) = queue.pop_front() {
        for button in buttons {
            my_microwave.set(display);
            button(&mut my_microwave);
            if results.insert(my_microwave.enter()) {
                queue.push_back(my_microwave.enter());
            }
        }
    }
    let res = results.into_iter().sum();
    println!("Day 5 Part 2: {res}");
    res
}

#[test]
fn test_microwave_methods() {
    let mut my_microwave = Microwave::new();
    my_microwave.append::<5>();
    assert_eq!(my_microwave.enter(), 5);
    my_microwave.append::<0>();
    assert_eq!(my_microwave.enter(), 50);
    my_microwave.append::<5>();
    my_microwave.replace::<5, 8>();
    assert_eq!(my_microwave.enter(), 808);
    my_microwave.bksp();
    assert_eq!(my_microwave.enter(), 80);
    my_microwave.octal();
    assert_eq!(my_microwave.enter(), 120);
    my_microwave.multiply::<2>();
    assert_eq!(my_microwave.enter(), 240);
    my_microwave.divide::<7>();
    assert_eq!(my_microwave.enter(), 34);
}

#[test]
fn test_example() {
    let buttons = vec![
        Microwave::append::<9>,
        Microwave::multiply::<9>,
        Microwave::divide::<2>,
        Microwave::replace::<1, 9>,
        Microwave::octal,
        Microwave::bksp,
    ];

    assert_eq!(solve1(&buttons), 4268);
    assert_eq!(solve2(&buttons), 35332647);
}
