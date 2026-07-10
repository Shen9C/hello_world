pub fn run() {
    println!("\n--- Pattern Matching Exercises ---");
    
    enum Coin {
        Penny,
        Nickel,
        Dime,
        Quarter,
    }
    
    fn value_in_cents(coin: Coin) -> u8 {
        match coin {
            Coin::Penny => 1,
            Coin::Nickel => 5,
            Coin::Dime => 10,
            Coin::Quarter => 25,
        }
    }
    
    println!("Quarter value: {} cents", value_in_cents(Coin::Quarter));
    
    let some_number: Option<i32> = Some(42);
    let no_number: Option<i32> = None;
    
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i + 1),
        }
    }
    
    println!("plus_one(Some(5)): {:?}", plus_one(Some(5)));
    println!("plus_one(None): {:?}", plus_one(None));
    
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    
    let dice_roll = 3;
    match dice_roll {
        1 => println!("You rolled a 1!"),
        2 => println!("You rolled a 2!"),
        3 => println!("You rolled a 3!"),
        4 | 5 => println!("You rolled a 4 or 5!"),
        6 => println!("You rolled a 6!"),
        _ => println!("Invalid roll"),
    }
    
    let numbers = (1, 2, 3);
    match numbers {
        (1, x, 3) => println!("Middle number: {}", x),
        _ => println!("Not matching pattern"),
    }
    
    let arr = [1, 2, 3, 4, 5];
    if let [first, second, ..] = arr {
        println!("First two: {} and {}", first, second);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    enum Coin {
        Penny,
        Nickel,
        Dime,
        Quarter,
    }
    
    fn value_in_cents(coin: Coin) -> u8 {
        match coin {
            Coin::Penny => 1,
            Coin::Nickel => 5,
            Coin::Dime => 10,
            Coin::Quarter => 25,
        }
    }
    
    #[test]
    fn test_pattern_matching() {
        assert_eq!(value_in_cents(Coin::Penny), 1);
        assert_eq!(value_in_cents(Coin::Nickel), 5);
        assert_eq!(value_in_cents(Coin::Dime), 10);
        assert_eq!(value_in_cents(Coin::Quarter), 25);
    }
    
    #[test]
    fn test_option_matching() {
        fn plus_one(x: Option<i32>) -> Option<i32> {
            match x {
                None => None,
                Some(i) => Some(i + 1),
            }
        }
        
        assert_eq!(plus_one(Some(5)), Some(6));
        assert_eq!(plus_one(None), None);
    }
}