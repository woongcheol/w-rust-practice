// 컴파일 실패 이유: Point<T>의 x와 y는 모두 같은 T 타입이어야 합니다.
// 해결: 서로 다른 두 타입이 필요하면 Point<T, U>로 정의합니다.

struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let _wont_work = Point { x: 5, y: 4.0 };
}
