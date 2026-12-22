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
    //     println!("{:?}", parse_and_double("21"));
    //     println!("{:?}", parse_and_double("x"));
    //
    //     println!("{:?}", sum_two("3", "4"));
    //     println!("{:?}", sum_two("3", "y"));
    //
    // println!("{:?}", "5".parse::<i32>()?); // ? can be only used in a function that returns Result
    // println!("{:?}", "x".parse::<i32>()?);
    // Ok(())

    // Exercise 3: Your own error, and panic or Result (5 min)
    // 1.  Make an enum AgeError with #[derive(Debug)] and two variants: NotANumber and TooBig(u32).
    // 2.  Write parse_age(s: &str) -> Result<u32, AgeError>.
    // If the text is not a number, return Err(AgeError::NotANumber).
    // If the number is over 150, return Err(AgeError::TooBig(n)). Otherwise return Ok(n).
    // 3.  Print the results for "30", "abc", and "200".
    // 4.  Write safe_divide(a: i32, b: i32) -> Result<i32, String>. It returns an Err with the text division by zero if b is 0.
    // 5.  Write two sentences. When do you use panic!, and when do you use Result? Give one example for each from this session.

    // println!("{:?}", parse_age("30"));
    // println!("{:?}", parse_age("abc"));
    // println!("{:?}", parse_age("200"));

    println!("{:?}", safe_divide(13, 4));
    println!("{:?}", safe_divide(13, 0));
    println!("{:?}", safe_divide(13, 123));
}

#[derive(Debug)]
enum AgeError {
    NotANumber,
    TooBig(u32),
}

// the E in Result<T, E> can be of any type
// a library error, a String, or an enum
fn safe_divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("division by zero"));
    } else {
        Ok(a / b)
    }
}

fn parse_age(s: &str) -> Result<u32, AgeError> {
    // let n = s.trim().parse::<u32>();
    // match n {
    //     Ok(v) => {
    //         if v <= 150 {
    //             Ok(v)
    //         } else {
    //             Err(AgeError::TooBig(v))
    //         }
    //     }
    //     Err(_) => Err(AgeError::NotANumber),
    // }
    // .map_err - changes the error type
    // if the result is ok(v) -> it stays ok(v)
    // if the result is Err(e) -> it becomes AgeError::NotANumber
    // |_| is a closure (in python lambda, go function literal)
    let n: u32 = s.parse().map_err(|_| AgeError::NotANumber)?;
    if n > 150 {
        return Err(AgeError::TooBig(n));
    }
    Ok(n)
}

fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let v = parse_number(a)? + parse_number(b)?;
    Ok(v)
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
