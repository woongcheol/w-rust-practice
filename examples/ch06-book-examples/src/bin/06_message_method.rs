#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq, Eq)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        println!("called with {self:?}");
    }
}

fn main() {
    let message = Message::Write(String::from("hello"));

    message.call();
}
