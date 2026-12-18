#![allow(unused)]

// 표준 π 테이블 정의: pi[i] = s[0..=i]에서 접두사=접미사 최대 길이
fn get_partial_match(pattern: &str) -> Vec<usize> {
    let bytes = pattern.as_bytes();
    let len = bytes.len();
    let mut pi = vec![0; len];

    // KMP로 자기 자신을 찾는다.
    // N을 N에서 찾는다. begin = 0이면 자기 자신을 찾아버리니까 안됨!
    let mut begin = 1;
    let mut matched = 0;

    // 비교할 문자가 N의 끝에 도달할 때까지 찾으면서 부분 일치를 모두 기록한다.
    while begin + matched < len {
        if bytes[begin + matched] == bytes[matched] {
            // n-1 부터 찾는데,, begin(차이가 1인 것 부터)
            matched += 1;
            pi[begin + matched - 1] = matched;
        } else {
            if matched == 0 {
                begin += 1; // p[begin+matched] 는 0인채로 지나감
            } else {
                begin += matched - pi[matched - 1]; //  (이미 일치한 길이 - 재사용 가능한 접두사 길이) 이동
                matched = pi[matched - 1]; // (재사용 가능한 접두사 길이) 는 이미 매칭된 것으로 유지함
            }
        }
    }
    pi
}

fn kmp_search(text: &str, pattern: &str) -> Vec<usize> {
    let text_bytes = text.as_bytes();
    let pat_bytes = pattern.as_bytes();
    let n = text_bytes.len();
    let m = pat_bytes.len();
    let mut ret = Vec::new();

    if m == 0 || n < m {
        return ret;
    }

    // pi[i] = N[..i]의 접미사도 되고 접두사도 되는 문자열의 최대 길이
    let pi = get_partial_match(pattern); // pi[0] 제외, 1..n-i 서브 문자열의 접두접미 최대 길이

    // begin = matched = 0에서부터 시작
    let mut begin = 0;
    let mut matched = 0;

    while begin <= n - m {
        // 만약 H의 해당 글자가 N의 해당 글자와 같다면
        if matched < m && text_bytes[begin + matched] == pat_bytes[matched] {
            matched += 1;
            // 결과적으로 m글자가 모두 일치했다면 답에 추가한다.
            if matched == m {
                ret.push(begin);
            }
        } else {
            // 예외: matched가 0인 경우에는 다음 칸에서부터 계속
            if matched == 0 {
                begin += 1;
            } else {
                begin += matched - pi[matched - 1];
                // begin을 옮겼다고 처음부터 다시 비교할 필요가 없다.
                // 옮긴 후에도 pi[matched-1]만큼은 항상 일치하기 때문이다.
                matched = pi[matched - 1];
            }
        }
    }
    ret
}

fn main() {
    // 테스트용
    let text = "ababacababab";
    let pattern = "ababab";

    let matches = kmp_search(text, pattern);
    println!("Text:    {}", text);
    println!("Pattern: {}, {:?}", pattern, get_partial_match(pattern)); // debug
    println!("Matches at: {:?}", matches); // 기대값: [6]
}
