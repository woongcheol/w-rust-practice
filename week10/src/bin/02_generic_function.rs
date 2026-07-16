// Rust Book 예제 10-5의 컴파일 오류를 PartialOrd 바운드로 완성한 예제입니다.

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    // T는 구체 타입을 대신하는 타입 매개변수입니다.
    // 본문에서 비교 연산을 사용하므로 PartialOrd 제약이 필요합니다.
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    // 호출 시 컴파일러가 T를 i32로 단형성화합니다.
    let number_list = vec![34, 50, 25, 100, 65];
    let largest_number = largest(&number_list);
    println!("The largest number is {largest_number}");
    assert_eq!(*largest_number, 100);

    // 같은 함수지만 이 호출에서는 T가 char가 됩니다.
    let char_list = vec!['y', 'm', 'a', 'q'];
    let largest_char = largest(&char_list);
    println!("The largest char is {largest_char}");
    assert_eq!(*largest_char, 'y');
}
