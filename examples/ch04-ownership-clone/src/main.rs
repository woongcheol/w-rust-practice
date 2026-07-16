fn main() {
    // String은 힙 데이터를 소유하므로 단순 대입하면 소유권이 이동합니다.
    // clone은 힙 데이터까지 복제하여 s1과 s2가 각각 값을 소유하게 합니다.
    let s1 = String::from("hello");
    let s2 = s1.clone();
    println!("s1: {s1}, s2: {s2}");

    // i32처럼 크기가 고정된 Copy 타입은 대입해도 원래 변수를 계속 쓸 수 있습니다.
    let x = 5;
    let y = x;
    println!("x: {x}, y: {y}");
}
