#![allow(unused_variables)]

//! Slide: enum: 가능한 값의 집합

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpAddrKind {
    V4,
    V6,
}

/// `IpAddrKind::V4`이면 `"IPv4"`, `IpAddrKind::V6`이면 `"IPv6"`를 반환하세요.
pub fn route_kind(kind: IpAddrKind) -> &'static str {
    todo!("kind를 match로 분기해 문자열을 반환하세요")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_ip_kind() {
        assert_eq!(route_kind(IpAddrKind::V4), "IPv4");
        assert_eq!(route_kind(IpAddrKind::V6), "IPv6");
    }
}
