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
}
