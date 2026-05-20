#![allow(unused_variables)]

//! Slide: match: 패턴 기반 분기

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

/// 동전의 센트 값을 반환하세요.
pub fn cents(coin: Coin) -> u8 {
    todo!("Coin의 모든 배리언트를 match로 처리하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_coin_value() {
        assert_eq!(cents(Coin::Penny), 1);
        assert_eq!(cents(Coin::Nickel), 5);
        assert_eq!(cents(Coin::Dime), 10);
        assert_eq!(cents(Coin::Quarter), 25);
    }
}
