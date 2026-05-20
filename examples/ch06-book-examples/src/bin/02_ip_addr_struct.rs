#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IpAddrKind {
    V4,
    V6,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IpAddr {
    kind: IpAddrKind,
    address: String,
}

fn main() {
    let home = IpAddr {
        kind: IpAddrKind::V4,
        address: String::from("127.0.0.1"),
    };
    let loopback = IpAddr {
        kind: IpAddrKind::V6,
        address: String::from("::1"),
    };

    println!("{home:?}");
    println!("{loopback:?}");
}
