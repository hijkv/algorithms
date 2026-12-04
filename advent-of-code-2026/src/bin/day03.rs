#![allow(unused)]

use std::collections::HashMap;
use std::time::Instant;

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .lines() // 줄 단위 반복자 (\r\n도 처리됨)
        .filter(|l| !l.is_empty()) // 빈 줄 제거
        .map(|l| l.as_bytes().to_vec()) // "#..#" → [b'#', b'.', b'.', b'#']
        .collect() // Vec<Vec<u8>>로 모으기
}

fn report(grid: &[Vec<u8>]) {
    for row in grid {
        for &c in row {
            print!("{}", c as char);
        }
        println!();
    }
}

fn part1(input: &str) -> u64 {
    let grid = parse(input);
    // report(&grid);

    let ylen = grid.len();
    let xlen = grid[0].len();

    //count
    let mut ans = 0u64;
    for y in 0..ylen {
        for x in 0..xlen {
            if grid[y][x] != b'#' {
                continue;
            }
            for n in 1.. {
                if y + n >= ylen || x + n >= xlen {
                    break;
                }
                if grid[y + n][x] == b'#' && grid[y][x + n] == b'#' && grid[y + n][x + n] == b'#' {
                    ans += 1;
                }
            }
        }
    }
    ans
}

fn part2(input: &str) -> u64 {
    let grid = parse(input);
    // report(&grid);

    let ylen = grid.len();
    let xlen = grid[0].len();

    //count
    let mut ans = 0u64;
    for y in 0..ylen {
        for x in 0..xlen {
            for n in 1.. {
                if y + n >= ylen || x + n >= xlen {
                    break;
                }
                for idx in 0..n {
                    if grid[y][x + idx] == b'#'
                        && grid[y + idx][x + n] == b'#'
                        && grid[y + n][x + n - idx] == b'#'
                        && grid[y + n - idx][x] == b'#'
                    {
                        ans += 1;
                    }
                }
            }
        }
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
