// Rust Book 예제 10-1~10-4: 제네릭을 배우기 전에 중복을 함수로 추출합니다.

fn largest_i32(list: &[i32]) -> &i32 {
    // 첫 원소를 현재 최댓값으로 잡고 나머지 원소와 차례로 비교합니다.
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn largest_char(list: &[char]) -> &char {
    // 타입만 다를 뿐 largest_i32와 알고리즘은 완전히 같습니다.
    // 다음 예제에서는 이 중복을 제네릭 함수 하나로 합칩니다.
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];
    let largest_number = largest_i32(&number_list);
    println!("The largest number is {largest_number}");
    assert_eq!(*largest_number, 100);

    let char_list = vec!['y', 'm', 'a', 'q'];
    let largest_char = largest_char(&char_list);
    println!("The largest char is {largest_char}");
    assert_eq!(*largest_char, 'y');
}
