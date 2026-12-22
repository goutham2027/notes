### Errors
Option said "a value or nothing". Result says "a value or an error, and the error tells why"

Rust has no exceptions. A function that can fail returns a `Result`. It is an enum in the standard library like `Option`

```rust
enum Result<T, E> {
    Ok(T), // success: holds the value
    Err(E), // failure: holds the error
}
```
`T` is the type of the good value. `E` is the type of the error.

**Handle a `Result` with match.**

```rust
match "42".parse.::<i32>() {
    Ok(n) => println!("number {n}"),
    Err(e) => println("error: {e}"),
}
```

`unwrap()` - stops the program (panic).
`expect("text")` - stops the program (panic) with your text. Better than `unwrap`
`unwrap_or(0)` - Gives the default value `0`.

**Return a result**
A function that can fail returns a `Result`. The caller must handle it.
```rust
use st::num::ParseIntError;

fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse::<i32>() // already a result return as is
}
```

**The ? operator**
- is a short way to pass an error up
- the fn that uses `?` must return a `Result` or an `Option`.
- `?` on a Result needs a fn that returns a Result.
- `?` on an Option needs a function that returns an Option
- We cannot mix Result and Option
```rust
fn parse_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n = parse_number(s)?; // on Err: return the Err from here
    ok(n * 2)
}
```

**panic! or Result?**
- stops the program at once.
- Use Result for expected failures
- `?` does the work of `if err != nil { return err }` in go.

- Use `Result` when failure is expected and the caller can react
- Use `panic!` or `unwrap` or `expect` when the failure is a bug or the program cannot go on

what unwrap does?
unwrap takes the value out of an Option or a Result. If there is no value, the program panics
