#![allow(unused_variables)]

//! Concept: Rust의 안전성과 설계

/// `name`의 소유권을 받아 `suffix`를 뒤에 붙인 새 `String`을 반환하세요.
/// 이 함수는 값을 빌리는 것이 아니라 소유권을 받아 수정한 뒤 다시 돌려줍니다.
pub fn append_suffix(name: String, suffix: &str) -> String {
    todo!("name을 가변 변수로 받아 suffix를 붙인 뒤 반환하세요")
}

/// 두 문자열을 빌려서 더 긴 문자열의 길이를 반환하세요.
/// 문자열을 소유할 필요 없이 읽기만 하므로 `&str` 참조만 사용합니다.
pub fn longer_len(left: &str, right: &str) -> usize {
    todo!("left와 right의 길이를 비교하세요")
}

/// `logs`를 가변 참조로 받아 `message`를 로그 끝에 추가하세요.
/// 호출자가 가진 `Vec<String>`의 소유권은 가져오지 않고, 잠시 빌려서 수정합니다.
pub fn push_log(logs: &mut Vec<String>, message: &str) {
    todo!("logs에 message를 String으로 바꿔 추가하세요")
}

/// 문자열 목록에서 첫 번째 비어 있지 않은 문자열을 찾아 반환하세요.
/// 없을 수 있는 결과이므로 `Option<&str>`로 표현합니다.
pub fn first_non_empty(values: &[String]) -> Option<&str> {
    todo!("첫 번째 비어 있지 않은 문자열을 Option으로 반환하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_then_returns_owned_string() {
        let result = append_suffix(String::from("rust"), " book");

        assert_eq!(result, "rust book");
    }

    #[test]
    fn reads_borrowed_strings() {
        let left = String::from("rust");
        let right = String::from("ownership");

        assert_eq!(longer_len(&left, &right), 9);
        assert_eq!(left, "rust");
        assert_eq!(right, "ownership");
    }

    #[test]
    fn mutates_through_mutable_reference() {
        let mut logs = vec![String::from("start")];

        push_log(&mut logs, "ready");

        assert_eq!(logs, vec![String::from("start"), String::from("ready")]);
    }

    #[test]
    fn returns_optional_borrowed_value() {
        let values = vec![String::new(), String::from("rust"), String::from("book")];
        let empty_values = vec![String::new(), String::new()];

        assert_eq!(first_non_empty(&values), Some("rust"));
        assert_eq!(first_non_empty(&empty_values), None);
    }
}
