#![allow(unused)]

use std::collections::HashMap;
use std::time::Instant;

fn part1(input: &str) -> u64 {
    let mut map: HashMap<u32, u32> = HashMap::new(); // (ID -> 횟수)
    for l in input.lines() {
        let id: u32 = l.trim().parse().unwrap();
        *map.entry(id).or_insert(0) += 1;
    }
    let mut v: Vec<(u32, u32)> = map.into_iter().map(|(id, c)| (c, id)).collect();
    v.sort();

    let mut ans = 1;
    for &(_, id) in v.iter().rev().take(3) {
        // 뒤에서 3개 = 가장 많이 나온 3개
        ans *= id as u64;
    }
    ans
}

fn part2(input: &str) -> u64 {
    let mut map: HashMap<u32, u32> = HashMap::new(); // (ID -> 횟수)
    for l in input.lines() {
        let id: u32 = l.trim().parse().unwrap();
        *map.entry(id).or_insert(0) += 1;
    }
    let mut v: Vec<(u32, u32)> = map.into_iter().map(|(id, c)| (c, id)).collect();
    v.sort();

    let mut ans = 1;
    for &(_, id) in v.iter().take(3) {
        ans *= id as u64;
    }
    ans
}

fn read_input() -> String {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("input/{}.txt", env!("CARGO_BIN_NAME")));
    std::fs::read_to_string(&path).unwrap()
}

fn main() {
    let input = read_input();

    let t = Instant::now();
    let p1 = part1(&input);
    println!("part1 : {p1}  ({:.2?})", t.elapsed());

    let t = Instant::now();
    let p2 = part2(&input);
    println!("part2 : {p2}  ({:.2?})", t.elapsed());
}
