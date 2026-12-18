
`rustup` installs and updates rust

`cargo` is the build tool and package manager

```bash
rustc --version
cargo --version
```

Add `. "$HOME/.cargo/env"` to `.bashrc` or `.zshrc`. To restart zsh, use `zsh -l`

starting a new project
`cargo new <project_name>`

`cargo.toml` hold the project settings.

main is the starting point as in `golang`
`src/main.rs`

Compiles and runs the project
`cargo run`

`cargo build` only compiles

```rust
fn main() {
    println!("Hello World");
}
```

println! -> is a macro not a function

what is a macro?
- The `!` after the name show that is a macro
- A macro is code that writes more code. The compiler expands the macro into normal Rust code before it compiles the program.

### Variables
- In rust variables cannot change by default
```rust
let count = 5;
count = count + 1; // gives compiler error

let mut count = 5;
count = count + 1;
```

Shadowing
- Declaring variables with the same name
- mut changes the value, type stays the same
- shadowing makes a new variable, type can change
```rust
let age = "age is 42";
println!("{age}");
let age: i32 = 24;
// let age = "53";
// unwrap stops the program if the text is not a number
// let age: i32 = age.parse().unwrap()
```

### Functions
```rust
fn functionname(c: f64) -> f64 {}
```

### Conditionals
```rust
// 5 is not included
for i in 1..5 {}

// 5 is included
for i in 1..=5 {}

let names = vec!["a", "b", "c"];
for name in &names {}

for (i, name) in names.iter().enumerate() {}
```

### Types
- Rust checks every type at the compile time.

- signed integer - i8, i32, i64 - i32 is the default
- unsigned integer - u8, u32, u64 - no negative values
- float - f32, f64 - f64 is the default
- boolean - true, false, type bool
- character 'a' - type char. It is 4 bytes and holds one unicode character
- checked_add returns Option: None on overflow.
- wrapping_add wraps to 0.
- saturating_add stays at 255.

```
// _ makes numbers easy to read
let big: i64 = 3_000_000_000;
println!(i64);

7/2.0 is a compile error
```

### Tuples
- holds a fixed number of values, the types can differ
```rust
let t = (1, "two", 3.0);
let (a, b, c) = t
    println!("{}", t.0)
```

### Arrays
Arrays hold a fixed number of values. The type is same for all values.
The length is part of the type
```rust
let arr: [i32; 3] = [10, 20, 30];
println!("{} {}", arr[0], arr.len());
```

- use `as` for type conversion `avg as f64`

### Control flow
- Everything is an expression. An expression gives a value.
- A statement ends with `;` and gives no value.
- A block {...} gives the value of its last line, if that line has no `;`.
```rust
let y = {
    let x = 3;
    x + 1 // this block gives 4 because there is no ;
}
```
- `if` is an expression
- `loop`  runs until `break`
```rust
let mut count = 0;
let found = loop {
    count += 1;
    if count == 10;
    break count * 2;
}; uint
```
- `while`
```rust
while n > 0 {
    println!("{n}")
    n -=1
}
```
- A label is a name for a loop.
```rust
'outer: for i in 1..4 {
    for j in 1..4 }
    if i*j == 4 {
        break 'outer; // stops both loops
    }
    println!("{i} {j}");
}
```

### Slices
String and &str
- A `String` owns its text on the heap. It can grow.
- A `&str` is a borrowed view of text: a pointer and a length.
- Fixed text in quotes, such as "hello", is a `&str`.
- String slice uses a range in [] to borrow a part of a string
```rust
let s = String::from("hello world");
let hello = &s[0..5] // hello
let world = &s[6..] // world
let all = &s[..] // hello world
```
- A slice has no owner. It borrows from `s`, so the borrow rules apply

- Array slice is an array or a `Vec` gives a slice in the same way. The type is `&[T]`
```rust
let arr = [1, 2, 3, 4, 5];
let part: &[i32] = &arr[1..4]; // [2, 3, 4]
```
- A slice keeps the owner safe. The compiler stops you from changing the owner while a slice exists.
```rust
let mut s = String::from("hello world");
let w = first_word(&s); // w borrows from s
s.clear(); // error: mutable borrow while w is in use
println!("{w}");
```

- A string is `UTF-8`. Some letters use more than 1 byte.
```rust
let t = String::from("héllo");
t.len(); // 6 bytes
t.chars().count() // 5 letters
```

- `vec!` is a macro that makes a `Vec`. A `Vec` is a list that can grow. The `!` show that it is a macro.
- `vec![a, b, c]` lists the values. `vec![x; n]` repeates `x` for `n` times.
- A `Vec` lives on the heap and can grow. An array has a fixed length
- what is a macro?
  - A macro is a code that writes more code.
  - The compiler expands the macro into normal Rust code before it compiles the program.
  - The `!` after the name shows a macro.

### Enums
An enum is a type with a fixed list of variants
```rust
enum Direction {
  North,
  East,
  South,
  West,
}

let d = Direction::North

// enums can hold data
#[dervive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle {width: f64, height: f64},
    Triangle(f64, f64),
}

let c = Shape::Circle(1.0);
```

### Match
`match` compares a value with patterns, called arms. Rust runs the first arm that fits.
- Each arm gives a value, and all arms must have the same type
- An arm is one branch of a `match`. It has a pattern, then `=>` then code to run. Left of `=>` is pattern
and right of `=>` is code that runs if pattern fits.
- Match must cover every case.
```rust
fn area(shape &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h) => width * height,
        Shape::Triangle(b, h) => 0.5 * base * height,
    }
}
```

- Use `_` for 'ALL OTHER CASES' and use `_` inside a pattern to ignore a value.
```rust
match shape {
    Shape::Circle(_) => "round",
    _ => "has corners",
}
```

- short match
```rust
if let Shape::Circle(r) = shape {
    println!("radius {r}");
}
```

### Option
Rust has no `null`. A value that may be missing has the type `Option<T>`. It is an enum from the std lib.
```rust
enum Option<T> {
    Some(T), // a value
    None, //no value
}

let a: Option<i32> = Some(5);
let b: Option<i32> = None;
```
- We cannot use an `Option<i32>` as an `i32`. `a + 1` is a compile error.
```rust
match a {
    Some(x) => println!("got {x}"),
    None => println!("nothing"),
}
a.unwrap_or(0); // value or 0 if None
```
- `unwrap` gives the value but it stops the program on `None`.


- Short rule: return `&'static str` for fixed text and return `String` for text that we build at run time


- `Option` is a generic type. `Option<i32>` is an option that may hold an `i32`.
- It is an enum.
- `Some(v)` means - if the option has a value, call it v
```rust
enum Option<T> {
    Some(T), // holds a value of type T
    None, // holds nothing
}
```
