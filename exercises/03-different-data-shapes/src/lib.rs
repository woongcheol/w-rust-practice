#![allow(unused_variables)]

//! Slide: 배리언트마다 다른 데이터 형태

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

/// IPv4는 `"127.0.0.1"` 형태로, IPv6는 내부 문자열을 그대로 반환하세요.
pub fn format_ip(addr: IpAddr) -> String {
    todo!("서로 다른 데이터 형태를 match로 처리하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_different_payload_shapes() {
        assert_eq!(format_ip(IpAddr::V4(127, 0, 0, 1)), "127.0.0.1");
        assert_eq!(format_ip(IpAddr::V6(String::from("::1"))), "::1");
    }
}
