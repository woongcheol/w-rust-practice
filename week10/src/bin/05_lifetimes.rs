// Rust Book 예제 10-16~10-25: 라이프타임으로 참조자의 관계를 표현합니다.

use std::fmt::Display;

// 반환 참조자는 x와 y 중 하나이므로 세 참조자에 같은 라이프타임 'a를 연결합니다.
// 실제 반환값의 유효 범위는 두 입력 라이프타임 중 더 짧은 쪽입니다.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// 라이프타임 생략 규칙에 따라 반환 참조자의 라이프타임이 s와 같다고 추론됩니다.
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (index, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..index];
        }
    }

    s
}

// 구조체가 참조자를 필드로 가지면 참조자가 구조체보다 오래 살아야 합니다.
#[derive(Debug)]
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    // &self가 있으므로 생략 규칙이 반환값을 self의 라이프타임과 연결합니다.
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}

// 타입 매개변수, 트레이트 바운드, 라이프타임을 한 함수에서 함께 사용할 수 있습니다.
fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, announcement: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {announcement}");
    longest(x, y)
}

fn main() {
    let string1 = String::from("long string is long");

    {
        let string2 = String::from("xyz");
        // result를 string2가 살아 있는 안쪽 스코프에서만 사용하므로 유효합니다.
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {result}");
        assert_eq!(result, "long string is long");
    }

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("문장을 찾지 못했습니다");
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    println!("excerpt: {excerpt:?}, level: {}", excerpt.level());
    assert_eq!(
        excerpt.announce_and_return_part("라이프타임 구조체 예제"),
        "Call me Ishmael"
    );

    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("rust"), "rust");

    let result = longest_with_an_announcement(
        "abcd",
        "xyz",
        "제네릭, 트레이트, 라이프타임을 함께 사용합니다.",
    );
    assert_eq!(result, "abcd");

    // 문자열 리터럴은 프로그램 전체에 포함되므로 'static 라이프타임을 가집니다.
    let static_text: &'static str = "I have a static lifetime.";
    println!("{static_text}");
}
