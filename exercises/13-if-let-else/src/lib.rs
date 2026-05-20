#![allow(unused_variables)]

//! Slide: if let + else

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(String),
}

/// `Quarter(state)`이면 state를 메시지로 반환하세요.
/// 그 외 동전이면 `count`를 1 증가시키고 `None`을 반환하세요.
pub fn quarter_message_or_count(coin: Coin, count: &mut u32) -> Option<String> {
    todo!("if let + else로 특별 케이스와 나머지를 나누세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_quarter_and_counts_others() {
        let mut count = 0;

        assert_eq!(
            quarter_message_or_count(Coin::Quarter(String::from("Alaska")), &mut count),
            Some(String::from("quarter from Alaska"))
        );
        assert_eq!(count, 0);

        assert_eq!(quarter_message_or_count(Coin::Penny, &mut count), None);
        assert_eq!(quarter_message_or_count(Coin::Dime, &mut count), None);
        assert_eq!(count, 2);
    }
}
