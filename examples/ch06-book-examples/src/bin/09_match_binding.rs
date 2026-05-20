#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UsState {
    Alabama,
    Alaska,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

fn main() {
    let coin = Coin::Quarter(UsState::Alaska);

    println!("value: {}", value_in_cents(coin));
}
