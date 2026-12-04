#![allow(unused)]

use std::time::Instant;

const COLORS: &str = "roygbv";

fn color_idx(c: char) -> Option<usize> {
    COLORS.find(c)
}

fn dist(from: usize, to: usize) -> u64 {
    ((to + 5 - from) % 6 + 1) as u64
}

fn part1(input: &str) -> u64 {
    let mut ans: u64 = 0;
    let mut pos: usize = 0;

    for to in input.chars().filter_map(color_idx) {
        let d = dbg!(dist(pos, to));
        //println!("n {} pos {} dist {}", n, pos, d);
        ans += d;
        pos = to;
        // println!(" {} -> ans:{} pos: {}", c, ans, pos );
    }
    ans
}

fn part2(input: &str) -> u64 {
    let mut count = [0u64; 6];
    for i in input.chars().filter_map(color_idx) {
        count[i] += 1;
    }

    // r(0) → v(5) → b(4) → g(3) → y(2) → o(1)
    let mut ans: u64 = 0;
    let mut pos = 0;
    for k in 0..6 {
        let c = (6 - k) % 6; // 0, 5, 4, 3, 2, 1
        if count[c] == 0 {
            continue;
        }
        ans += dist(pos, c) + (count[c] - 1) * 6;
        pos = c;
    }
    ans
}

fn read_input() -> String {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("input/{}.txt", env!("CARGO_BIN_NAME")));
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("입력 파일을 읽을 수 없음: {path}"))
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

// test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovy"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
