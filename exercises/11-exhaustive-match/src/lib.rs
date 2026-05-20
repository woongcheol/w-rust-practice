#![allow(unused_variables)]

//! Slide: match는 철저해야 한다

/// 주사위 값에 따라 동작 이름을 반환하세요.
///
/// - `3` -> `"add_hat"`
/// - `7` -> `"remove_hat"`
/// - 그 외 -> `"move_player"`
pub fn dice_action(dice_roll: u8) -> &'static str {
    todo!("포괄 패턴으로 나머지 값을 처리하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_specific_and_remaining_cases() {
        assert_eq!(dice_action(3), "add_hat");
        assert_eq!(dice_action(7), "remove_hat");
        assert_eq!(dice_action(1), "move_player");
        assert_eq!(dice_action(6), "move_player");
    }
}
