// RESULTS AND OPTIONS

pub enum Option<T> {
    Some(T),
    None,
}

fn main() {
    let a = divide(12, 4);
    let b = divide(10, 0);

    // Trick #1: Use match to handle the result
    match a {
        Result::Ok(v) => println!("val = {}", v),
        _ => {}
    }

    // Trick #2: Use if let to handle the result
    if let Result::Ok(v) = a {
        println!("val = {}", v);
    }

    println!("a = {:?}, b = {:?}", a, b);
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Result::Err("Cannot divide by zero".to_string());
    }
    Result::Ok(a / b)
}
