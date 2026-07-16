// 컴파일 실패 이유: impl Summary 반환은 호출마다 한 가지 구체 타입이어야 합니다.
// 아래 두 분기는 NewsArticle과 Tweet이라는 서로 다른 타입을 반환합니다.

trait Summary {
    fn summarize(&self) -> String;
}

struct NewsArticle;
struct Tweet;

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        String::from("article")
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        String::from("tweet")
    }
}

fn returns_summarizable(switch: bool) -> impl Summary {
    if switch { NewsArticle } else { Tweet }
}

fn main() {
    println!("{}", returns_summarizable(true).summarize());
}
