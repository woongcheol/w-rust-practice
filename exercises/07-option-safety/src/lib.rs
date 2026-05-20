#![allow(unused_variables)]

//! Slide: Option<T>가 안전한 이유

/// `left`와 `right`가 모두 `Some`이면 두 값을 더해 `Some`으로 반환하세요.
/// 둘 중 하나라도 `None`이면 `None`을 반환하세요.
pub fn checked_add(left: Option<i32>, right: Option<i32>) -> Option<i32> {
    todo!("두 Option 값을 match로 동시에 처리하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_only_when_both_values_exist() {
        assert_eq!(checked_add(Some(2), Some(3)), Some(5));
        assert_eq!(checked_add(Some(2), None), None);
        assert_eq!(checked_add(None, Some(3)), None);
        assert_eq!(checked_add(None, None), None);
    }
}
