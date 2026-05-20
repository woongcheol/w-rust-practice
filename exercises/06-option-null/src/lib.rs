#![allow(unused_variables)]

//! Slide: Option<T>: null 대신 타입으로 표현

/// 공백을 제거한 입력이 비어 있으면 `None`, 값이 있으면 `Some(String)`을 반환하세요.
pub fn parse_username(input: &str) -> Option<String> {
    todo!("값이 없을 수 있는 상황을 Option으로 표현하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_missing_value_as_none() {
        assert_eq!(parse_username("woong"), Some(String::from("woong")));
        assert_eq!(parse_username("  rust  "), Some(String::from("rust")));
        assert_eq!(parse_username("   "), None);
    }
}
