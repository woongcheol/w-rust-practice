#![allow(unused_variables)]

//! Slide: Option<T>를 match로 처리하기

/// 값이 있으면 1을 더한 `Some`을 반환하고, 값이 없으면 `None`을 반환하세요.
pub fn plus_one(value: Option<i32>) -> Option<i32> {
    todo!("Option<i32>를 match로 처리하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_one_to_option() {
        assert_eq!(plus_one(Some(5)), Some(6));
        assert_eq!(plus_one(Some(-1)), Some(0));
        assert_eq!(plus_one(None), None);
    }
}
