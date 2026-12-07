Borrowing
A reference lets code use a value without owning it. This is called borrowing.
The owner keeps the value. A reference is a copy and not a move.

Shared Reference `&T`: It lets you to read
```rust
fn length(s: &String) -> usize {
    s.len()
}

let s = String::from("hello");
let len = length(&s); // borrow s
println!("{s} has {len} bytes"); // s is still valid
```

Mutable reference `&mut T`. It lets you change the value.
```rust
fn add_text(s: &mut String) {
    s.push_str(", world!");
}

let mut t = String::from("Hello");
add_text(&mut t);
println!("{t}"); // hi, world
```

Use `*` to reach the value behind a `&mut`
```rust
let mut x = 5;
let r = &mut x;
*r += 1; // x is 6
```

2 borrow rules
1. At one time, you can have many `&T` or one `&mut T`. Not both
2. A reference must not live longer than the value it points to. There are no dangling references.

The compiler checkes these rules.

A rust reference is not a C pointer. It is never null, and is always valid.

Parameter type `&str`. For text that a function only reads use `&str` not `&String`. It accepts `&String` and text in quotes.
```rust
fn length_str(s: &str) -> usize { s.len() }

length_str(&name) // works with a String
length_str("literal") // works with fixed text
```
