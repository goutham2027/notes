Python, Ruby and Go use a garbage collector. It frees memory while the program runs. Rust has none.

The compiler uses three rules and frees memory at the right time.

1. Each value has one owner (a variable)
2. There is only one owner at a time
3. When the owner goes out of scope, Rust drops the value. This frees its memory.

Move: if we give a value to another variable or a function, the value moves. The old variable isn't valid after that.
"hello" is a &str - fixed text in the program
`String::from("hello")` is a `String:text` on the heap that can grow and
has an owner.

```rust
let s1 = String::from("a");
let s2 = s1;
println!("{s1}") // error: borrow of moved value: s1
```

Clone: to make a real copy, use clone.
```rust
let s2 = s1.clone();
```

Copy Types
- Small types on the stack, such as i32, f64, bool, char and tuples of these types are copied not moved. Both variables stay valid
- A tuple with a String inside, such as (i32, String) is not Copy - it Moves.
```rust
let a = 5;
let b = a;
println!("{a} {b}") // works
```

- A function parameter takes ownership in the same way
```rust
fn takes(t: String) { println!("{t}"); }

let s = String::from("hello");
takes(s); // s moves into takes
println!("{s}") // s is not valid here
```

Drop: Rust drops a value at the end of the block of its owner.
