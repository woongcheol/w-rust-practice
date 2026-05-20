#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq, Eq)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 255, 0),
    ];

    for message in messages {
        println!("{message:?}");
    }
}
