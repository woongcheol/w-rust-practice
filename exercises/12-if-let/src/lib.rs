#![allow(unused_variables)]

//! Slide: if let: 한 패턴만 관심 있을 때

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    Point(i32),
    Range(i32, i32),
}

/// `loc`가 `Range`이면 두 번째 값을 반환하고, `Point`이면 `None`을 반환하세요.
/// 한 패턴만 관심 있는 상황이므로 `if let`을 사용해 보세요.
pub fn range_max(loc: &Location) -> Option<i32> {
    todo!("if let으로 Range의 두 번째 값을 꺼내세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gets_range_max_with_if_let() {
        assert_eq!(range_max(&Location::Range(0, 5)), Some(5));
        assert_eq!(range_max(&Location::Range(-3, 12)), Some(12));
        assert_eq!(range_max(&Location::Point(7)), None);
    }
}
