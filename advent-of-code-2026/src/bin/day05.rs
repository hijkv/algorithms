#![allow(unused)]

use std::collections::BTreeSet;
use std::time::Instant;

fn press(val: u64, t: &str) -> u64 {
    match t {
        "oct" => format!("{val:o}").parse().unwrap(),
        "bksp" => val / 10,
        _ => {
            if let Some(a) = t.strip_prefix('*') {
                val * a.parse::<u64>().unwrap()
            } else if let Some(a) = t.strip_prefix('/') {
                val / a.parse::<u64>().unwrap()
            } else if let Some((a, b)) = t.split_once("->") {
                val.to_string().replace(a, b).parse().unwrap()
            } else {
                // [A]: 숫자 이어붙이기 ("09" 도 parse 하면 9 라서 val==0 처리 불필요)
                format!("{val}{t}").parse().unwrap()
            }
        }
    }
}

fn part1(input: &str) -> u64 {
    let buttons: Vec<&str> = input
        .split('[')
        .filter_map(|l| l.trim().strip_suffix(']'))
        .collect();

    let mut reach = BTreeSet::from([0u64]); // 단순 iter 는 HashSet=O(1) 이 빠름, BTreeSet=O(lon n)
    let mut frontier = vec![0u64];

    for _ in 0..3 {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in &buttons {
                let n = press(v, b);
                if reach.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
    }
    reach.iter().sum()
}

fn part2(input: &str) -> u64 {
    let tokens: Vec<&str> = input
        .split('[')
        .filter_map(|l| l.trim().strip_suffix(']'))
        .collect();
    let mut val = 0u64;
    val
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 버튼을 입력 순서대로 한 번씩 눌렀을 때의 결과
    fn run(seq: &str) -> u64 {
        seq.split('[')
            .filter_map(|l| l.trim().strip_suffix(']'))
            .fold(0, press)
    }

    #[test]
    fn test_press_sequences() {
        // 문제 예제들 (버튼 순서 -> 결과)
        assert_eq!(run(""), 0);
        assert_eq!(run("[9][oct][bksp]"), 1);
        assert_eq!(run("[9][/2][/2]"), 2);
        assert_eq!(run("[9][/2]"), 4);
        assert_eq!(run("[9][oct][/2]"), 5);
        assert_eq!(run("[9][*9][bksp]"), 8);
        assert_eq!(run("[9]"), 9);
        assert_eq!(run("[9][oct]"), 11);
        assert_eq!(run("[9][oct][oct]"), 13);
        assert_eq!(run("[9][/2][*9]"), 36);
        assert_eq!(run("[9][*9][/2]"), 40);
        assert_eq!(run("[9][9][/2]"), 49);
        assert_eq!(run("[9][*9]"), 81);
        assert_eq!(run("[9][*9][1->9]"), 89);
        assert_eq!(run("[9][9]"), 99);
        assert_eq!(run("[9][oct][9]"), 119);
        assert_eq!(run("[9][*9][oct]"), 121);
        assert_eq!(run("[9][9][oct]"), 143);
        assert_eq!(run("[9][*9][*9]"), 729);
        assert_eq!(run("[9][*9][9]"), 819);
        assert_eq!(run("[9][9][*9]"), 891);
        assert_eq!(run("[9][9][9] "), 999);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }
}
