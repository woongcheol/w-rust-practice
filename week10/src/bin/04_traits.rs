// Rust Book 예제 10-12~10-15: 트레이트로 여러 타입의 공통 동작을 정의합니다.

use std::fmt::{self, Display};

trait Summary {
    // 구현 타입이 반드시 제공해야 하는 메서드입니다.
    fn summarize_author(&self) -> String;

    // 트레이트는 다른 필수 메서드를 활용한 기본 구현을 제공할 수 있습니다.
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    // 기본 구현 대신 타입에 맞는 동작으로 재정의할 수 있습니다.
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

impl Display for Tweet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "@{}: {}", self.username, self.content)
    }
}

// impl Trait 문법: Summary를 구현한 어떤 타입의 참조자든 받을 수 있습니다.
fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// 같은 제약을 제네릭과 where 절로 표현할 수 있습니다.
fn notify_and_display<T>(item: &T)
where
    T: Summary + Display,
{
    println!("Breaking news! {} ({item})", item.summarize());
}

// 반환 위치의 impl Trait는 구체 타입을 숨기되 한 가지 타입만 반환합니다.
fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    }
}

struct Pair<T> {
    x: T,
    y: T,
}

// 모든 T에 생성자를 제공합니다.
impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// Display와 PartialOrd를 모두 구현한 T에서만 이 메서드를 제공합니다.
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

fn main() {
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from("The Penguins are once again the best hockey team in the NHL."),
    };

    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("people"),
        reply: false,
        retweet: false,
    };

    notify(&article);
    notify_and_display(&tweet);
    notify(&returns_summarizable());

    // 스터디에서는 사용되지 않는 데이터 필드도 확인하여 구조체의 전체 모양을 보존합니다.
    println!("article body: {}", article.content);
    println!("reply: {}, retweet: {}", tweet.reply, tweet.retweet);

    Pair::new(3, 7).cmp_display();
}
