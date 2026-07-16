// 컴파일 실패 이유: result가 참조할 수도 있는 string2가 먼저 소멸합니다.
// longest의 결과는 두 입력 중 더 짧은 라이프타임을 벗어날 수 없습니다.

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let string1 = String::from("long string is long");
    let result;

    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
    }

    println!("The longest string is {result}");
}
