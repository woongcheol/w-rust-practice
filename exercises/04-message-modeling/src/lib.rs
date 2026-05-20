#![allow(unused_variables)]

//! Slide: 여러 형태를 하나의 타입으로 묶기

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

/// 각 메시지를 사람이 읽기 쉬운 문자열로 설명하세요.
pub fn describe_message(message: Message) -> String {
    todo!("Message의 모든 배리언트를 match로 처리하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_message_variants() {
        assert_eq!(describe_message(Message::Quit), "quit");
        assert_eq!(
            describe_message(Message::Move { x: 3, y: 4 }),
            "move to (3, 4)"
        );
        assert_eq!(
            describe_message(Message::Write(String::from("hello"))),
            "write: hello"
        );
        assert_eq!(
            describe_message(Message::ChangeColor(255, 0, 0)),
            "change color to rgb(255, 0, 0)"
        );
    }
}
