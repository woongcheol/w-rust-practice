// 컴파일 실패 이유: 반환값이 x와 y 중 어느 참조자와 연결되는지 알 수 없습니다.
// 해결: x, y, 반환값에 같은 라이프타임 매개변수 'a를 지정합니다.

fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    println!("{}", longest("abcd", "xyz"));
}
