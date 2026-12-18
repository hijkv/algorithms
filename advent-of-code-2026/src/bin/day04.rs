#![allow(unused)]

use std::time::Instant;

/// 주어진 바코드에 대해 최소 명령어 수(최소 주기)를 반환
fn min_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let n = bytes.len();

    for k in 1..n {
        if is_valid_period(bytes, k) {
            return k;
        }
    }
    n // 최악의 경우: 전체 길이가 주기
}

/// 주기 k가 유효한지 검증
fn is_valid_period(bytes: &[u8], k: usize) -> bool {
    let n = bytes.len();

    for start in 0..k {
        let mut expected: Option<u8> = None;
        let mut pos = start;

        while pos < n {
            let c = bytes[pos];
            if c != b'?' {
                match expected {
                    None => expected = Some(c),            // 색을 처음 담는다.
                    Some(exp) if exp != c => return false, // 충돌! 주기 k 무효
                    _ => {}                                // 같은 색상 → 계속 진행
                }
            }
            pos += k;
        }
    }
    true
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| min_instructions(line.trim()) as u64)
        .sum()
}

fn part2(input: &str) -> u64 {
    let merged = input.lines().filter(|l| !l.is_empty()).collect::<String>();

    min_instructions(&merged) as u64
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

    #[test]
    fn test_examples() {
        // 문제 예제들
        assert_eq!(min_instructions("rgbrgbrgbr"), 3); // rgb 반복
        assert_eq!(min_instructions("?rv"), 2); // vr → vrv
        assert_eq!(min_instructions("o??v???y"), 5); // ovyvo
        assert_eq!(min_instructions("??bg?v??"), 4); // bvbg
        assert_eq!(min_instructions("??b?????"), 1); // b
        assert_eq!(min_instructions("???"), 1); // r

        // 예제 총합: 3+2+5+4+1+1 = 16
        let example_input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(part1(example_input), 16);
    }

    #[test]
    fn test_kmp_reference() {
        // kmp.rs의 정상 케이스들도 여전히 동작해야 함 (와일드카드 없을 때)
        assert_eq!(min_instructions("ababab"), 2); // "ab" 반복
        assert_eq!(min_instructions("aaaa"), 1); // "a" 반복
        assert_eq!(min_instructions("abcde"), 5); // 주기 없음 → 전체 길이
    }
}
