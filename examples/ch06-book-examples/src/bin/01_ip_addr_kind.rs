#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IpAddrKind {
    V4,
    V6,
}

fn route(ip_kind: IpAddrKind) {
    println!("route through {ip_kind:?}");
}

fn main() {
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    route(four);
    route(six);
    route(IpAddrKind::V4);
    route(IpAddrKind::V6);
}
