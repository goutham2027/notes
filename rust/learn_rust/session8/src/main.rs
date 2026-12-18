#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Triangle(f64, f64),
    Square(f64),
}

#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

fn turn_right(d: Direction) -> Direction {
    match d {
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
        Direction::North => Direction::East,
    }
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle { width, height } => width * height,
        Shape::Triangle(b, h) => 0.5 * b * h,
        Shape::Square(b) => b * b,
    }
}

// what is &'static -> type of a string reference that is valid for the whole run of the program
// fn describe(shape: &Shape) -> &'static str {
fn describe(shape: &Shape) -> &str {
    match shape {
        Shape::Circle(_) => "round",
        _ => "has corners",
    }
}

fn main() {
    // ex-1
    // 1.  Make an enum Shape with #[derive(Debug)] and three variants:
    //     ◦ Circle(f64) (the radius)
    //     ◦ Rectangle { width: f64, height: f64 }
    //     ◦ Triangle(f64, f64) (the base and the height)
    // 2.  Write a function area(shape: &Shape) -> f64 with one match and one arm for each variant. Use std::f64::consts::PI for the circle.
    // 3.  In main, make an array of three shapes: Circle(2.0), Rectangle { width: 3.0, height: 4.0 }, and Triangle(6.0, 5.0).
    // 4.  Use a for loop. For each shape, print the shape and its area with 2 decimals: println!("{:?} area {:.2}", s, area(s));.
    // 5.  The areas must be 12.57, 12.00, and 15.00.

    let shapes = [
        Shape::Circle(2.0),
        Shape::Rectangle {
            width: 3.0,
            height: 4.0,
        },
        Shape::Triangle(6.0, 5.0),
    ];
    //
    //     for s in shapes {
    //         println!("{:?} area {:.2}", s, area(&s));
    //     }

    //     1.  Remove the Triangle arm from area. Run it. Read the error. Which code does it show? Which variant does it name?
    //     2.  Put the arm back.
    //     3.  Add a function describe(shape: &Shape) -> &'static str. Use Shape::Circle(_) => "round" and _ => "has corners".
    //     4.  Add a fourth variant Square(f64) to Shape. Run it. Which function fails now: area or describe? Why?
    //     5.  Add a Square(f64) arm to area. The code compiles again.
    //     6.  Make a Direction enum with North, East, South, and West.
    //         Write turn_right(d: Direction) -> Direction with one arm for each.
    //         Use if let Direction::North = d to print north for turn_right(Direction::West).
    for s in shapes {
        println!("{:?} area {}", s, describe(&s));
    }

    println!("North -> turn right -> {:?}", turn_right(Direction::North));
    println!("West -> turn right -> {:?}", turn_right(Direction::West));

    // ex-3
    // 1.  Write first_even(values: &[i32]) -> Option<i32>. It returns Some(value) for the first even number, or None.
    // 2.  Print first_even(&[1, 3, 4, 6]) and first_even(&[1, 3]) with {:?}. The outputs must be Some(4) and None.
    // 3.  Write divide(a: f64, b: f64) -> Option<f64>. It returns None if b is 0.0.
    // 4.  Use match to print the result of divide(10.0, 4.0) (2.5), and cannot divide by zero for divide(1.0, 0.0).
    // 5.  Make let o: Option<i32> = Some(5); and try let t = o + 1;. Read the error.
    // 6.  Try None::<i32>.unwrap() in main. Run it. Read the message.
    // Hint: for step 1, write return Some(v); inside the loop, and None as the last line.
    println!("{:?}", first_even(&[1, 3, 4, 6]));
    println!("{:?}", first_even(&[1, 3]));

    let result = divide(10.0, 4.0);
    match result {
        Some(a) => println!("({a})"),
        None => println!("Cannot divide by zero"),
    };

    let result = divide(1.0, 0.0);
    match result {
        Some(a) => println!("({a})"),
        None => println!("Cannot divide by zero"),
    };

    // let o: Option<i32> = Some(5);
    // let t = o + 1; // this will result an error: cannot add integer to Option<i32>

    // None::<i32> is a None of type Option<i32>.
    // The <i32> tells Rusgt the type, because None alone
    // has no value to show it.
    // .unwrap() takes the value out of an Option, but there is no value -
    // so the program stops (panic) at runtime.
    // compiler cannot see this.
    // in real code, use:
    // match, if let, or unwrap_or()
    None::<i32>.unwrap(); // causes runtime panic
}

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None;
    }
    Some(a / b)
}

fn first_even(values: &[i32]) -> Option<i32> {
    // Some(T) is a pattern. It is used in a match arm, and it takes the value
    // out of an Option.
    for &v in values {
        if v % 2 == 0 {
            return Some(v);
        }
    }
    None
}
