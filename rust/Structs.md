### Structs
A struct is a type with named fields.
```rust
struct Rectangle {
    width: u32,
    height: u32,
}

let r = Rectangle{ width: 30, height: 50};
println!("{}", r.width); // 30
```

```rust
// print does not work for a struct
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
println!("{:?}", r)
```

To have methods on structs put functions in an `impl` block.
```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}
r.area() // 1500
```

Associated functions: A function in `impl` without a `self` is an associated function. You called it with `::` not with a dot. The usual name for a maker is `new`.
```rust
impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle {width, height}
    }
}

let r = Rectangle::new(30, 50);
```

3 forms of self

1. `&self` `=` `&T`  - Borrow to read - The method only reads
2. `&mut self` `=` `&mut T` - Borrow to change - The method changes a field.
3. `self` `=` `move` - Take ownership - The method uses up the value. The caller cannot use it aftrer the call

Refer to Ownership.md to understand borrow, mut and move
