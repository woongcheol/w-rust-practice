#![allow(unused_variables)]

//! Slide: enum에도 메서드를 붙일 수 있다

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

impl Message {
    /// `self`를 빌려 읽고, 메시지 종류를 문자열로 반환하세요.
    ///
    /// 기대값:
    /// - `Quit` -> `"quit"`
    /// - `Move { .. }` -> `"move"`
    /// - `Write(_)` -> `"write"`
    pub fn kind(&self) -> &'static str {
        todo!("&self를 match로 분기하세요")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_enum_method() {
        assert_eq!(Message::Quit.kind(), "quit");
        assert_eq!(Message::Move { x: 1, y: 2 }.kind(), "move");
        assert_eq!(Message::Write(String::from("hello")).kind(), "write");
    }
}
