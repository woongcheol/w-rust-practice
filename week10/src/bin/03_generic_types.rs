// Rust Book 예제 10-6~10-11: 구조체와 메서드에서 제네릭을 사용합니다.

#[derive(Debug, PartialEq)]
struct Point<X, Y> {
    x: X,
    y: Y,
}

// X와 Y가 어떤 타입이든 사용할 수 있는 메서드입니다.
impl<X, Y> Point<X, Y> {
    fn x(&self) -> &X {
        &self.x
    }

    // 메서드만의 타입 매개변수 X2, Y2를 새로 선언할 수 있습니다.
    // 결과는 self의 x(X)와 other의 y(Y2)를 조합합니다.
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X, Y2> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

// 구체 타입 Point<f32, f32>에만 제공되는 메서드입니다.
impl Point<f32, f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    // X와 Y에 같은 타입을 사용할 수도 있고 서로 다른 타입을 사용할 수도 있습니다.
    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 3.0, y: 4.0 };
    let integer_and_float = Point { x: 5, y: 4.0 };

    println!("integer.x = {}", integer.x());
    println!("distance = {}", float.distance_from_origin());
    println!("mixed types = {integer_and_float:?}");
    assert_eq!(float.distance_from_origin(), 5.0);

    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };
    let p3 = p1.mixup(p2);

    println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
    assert_eq!(p3, Point { x: 5, y: 'c' });

    // Option<T>와 Result<T, E>도 표준 라이브러리가 제공하는 제네릭 열거형입니다.
    let optional_number: Option<i32> = Some(10);
    let parsed_number: Result<i32, _> = "42".parse();
    assert_eq!(optional_number, Some(10));
    assert_eq!(parsed_number, Ok(42));
}
