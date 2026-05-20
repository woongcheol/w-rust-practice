#![allow(unused_variables)]

//! Slide: 배리언트에 데이터 붙이기

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpAddr {
    V4(String),
    V6(String),
}

/// 주소 문자열을 꺼내 반환하세요.
///
/// `IpAddr::V4(String::from("127.0.0.1"))`과
/// `IpAddr::V6(String::from("::1"))` 모두 내부 문자열을 반환하면 됩니다.
pub fn address_text(addr: IpAddr) -> String {
    todo!("배리언트가 가진 String을 꺼내 반환하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_variant_data() {
        assert_eq!(
            address_text(IpAddr::V4(String::from("127.0.0.1"))),
            "127.0.0.1"
        );
        assert_eq!(address_text(IpAddr::V6(String::from("::1"))), "::1");
    }
}
