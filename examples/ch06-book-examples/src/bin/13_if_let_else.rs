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

fn main() {
    let coin = Coin::Penny;
    let mut count = 0;

    match coin {
        Coin::Quarter(state) => println!("State quarter from {state:?}!"),
        _ => count += 1,
    }
    println!("count after match: {count}");

    let coin = Coin::Quarter(UsState::Alabama);
    if let Coin::Quarter(state) = coin {
        println!("State quarter from {state:?}!");
    } else {
        count += 1;
    }
    println!("count after if let: {count}");
}
