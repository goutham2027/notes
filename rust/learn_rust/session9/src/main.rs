use std::num::ParseIntError;

fn main() {
    // 1.  Add use std::num::ParseIntError; at the top of the file.
    // 2.  Write a function parse_number(s: &str) -> Result<i32, ParseIntError>. It removes spaces with s.trim() and parses the text as an i32.
    // 3.  In main, print the result of parse_number with {:?} for these texts: "42", " 17 ", "abc", "", and "99999999999".
    // 4.  Write down the five results. The Err results show three different reasons. Which three?
    // 5.  Write a match on parse_number("42"). Print number 42 for Ok, and error: ... with the error for Err. Test it with "x" too.
    // 6.  Try let n: i32 = "x".parse();. Read the error.
    //     let n = parse_number("42");
    //     match n {
    //         Ok(v) => println!("The number is {}", v),
    //         Err(e) => println!("Error is: \"{}\" and kind {:?}", e, e.kind()),
    //     }
    //     println!("{:?}", parse_number(" 17 "));
    //     println!("{:?}", parse_number(" abc "));
    //     println!("{:?}", parse_number(""));
    //     println!("{:?}", parse_number("99999999999"));
    //
    //     let n = parse_number("99999999999");
    //     match n {
    //         Ok(v) => println!("The number is {}", v),
    //         Err(e) => println!("Error is: \"{}\" and kind {:?}", e, e.kind()),
    //     }

    // let n: i32 = "x".parse(); // results in error

    // Exercise 2: The ? operator (5 min)
    // 1.  Write a function parse_and_double(s: &str) -> Result<i32, ParseIntError>. Call parse_number(s)?, and return Ok(n * 2).
    // 2.  Print parse_and_double("21") (Ok(42)) and parse_and_double("x").
    // 3.  Write sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> that parses both texts with ? and returns the sum. Test it with ("3", "4") and ("3", "y").
    // 4.  Put let n = "5".parse::<i32>()?; in a main that has no return type. Read the error.
    // 5.  Change main to fn main() -> Result<(), ParseIntError>, and add Ok(()) as the last line. Run it with "5" and then with "x". What does Rust print for the "x" case?
    println!("{:?}", parse_and_double("21"));
    println!("{:?}", parse_and_double("x"));

    // start from 3
}

fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    // ::<i32> - tells parse which type to make
    // It is called the turbofish
    // parse can make many types, so we need to explicitly mention that.
    // in python: int("42"), float("42")
    // in golang: strconv.Atoi or strconv.ParseFloat. In Rust there is one parse and the type picks the result.
    s.trim().parse::<i32>()
}

fn parse_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n = parse_number(s)?;
    Ok(n * 2)
}
