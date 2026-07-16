// 컴파일 실패 이유: T가 비교 연산을 지원한다는 보장이 없습니다.
// 해결: fn largest<T: PartialOrd>(...)처럼 트레이트 바운드를 추가합니다.

fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("{}", largest(&numbers));
}
