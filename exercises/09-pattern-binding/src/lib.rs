#![allow(unused_variables)]

//! Slide: 패턴으로 내부 값 바인딩

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(String),
}

/// `Quarter(state)`이면 내부 state를 꺼내 `Some(state)`로 반환하세요.
/// 나머지 동전이면 `None`을 반환하세요.
pub fn quarter_state(coin: Coin) -> Option<String> {
    todo!("패턴 안 변수로 내부 값을 바인딩하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_inner_value_from_pattern() {
        assert_eq!(
            quarter_state(Coin::Quarter(String::from("Alaska"))),
            Some(String::from("Alaska"))
        );
        assert_eq!(quarter_state(Coin::Dime), None);
    }
}
