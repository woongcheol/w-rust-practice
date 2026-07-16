// 컴파일 실패 이유: 함수 안에서 만든 String은 함수 종료 시 소멸합니다.
// 소유한 String을 반환하거나, 호출자가 소유한 입력의 참조자를 반환해야 합니다.

fn invalid_result<'a>() -> &'a str {
    let result = String::from("really long string");
    result.as_str()
}

fn main() {
    println!("{}", invalid_result());
}
