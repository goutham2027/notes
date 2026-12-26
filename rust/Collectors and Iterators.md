### Vec<T>
Vec<T> is a list that can grow. All items have the same type.
```rust
let mut v = vec![10, 20, 30];
v.push(40);
println!("{}", v[1]); // 20. Index out of range
println!("{:?}", v.get(9)); // None. get never panics
println!("{:?}", v.pop()); // Some(40)
println!("{:?}", v[10]); // Index out of range
```

`v.get(i)` returns an `Option`, so we need to handle the empty case.

### HashMap
`HashMap<K, V>` stores key value pairs. Add `use std::collections::HashMap;` at the top.

```rust
let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert("Ann".to_string(), 30);
println!("{:?}", ages.get("Ann")); // Some(30)
println!("{:?}", ages.get("Zed")); // None
```

`entry` method adds a key only when it is not there. Use it to count.
`or_insert(0)` gives `&mut u32` (referece). The `*` follows the reference to the number.

```rust
let mut counts: HashMap<char, u32> = HashMap::new();
for c in "hello".chars() {
    *counts.entry(c).or_insert(0) += 1;
}

println!("{}", counts[&'l']);
```

### Iterators
An iterator gives items one at a time. It is lazy. It does nothing until you ask for a result

```rust
let data = vec![1, 2, 3, 4, 5, 6];
let out: Vec<i32> = data
    .iter() // go over the items
    .filter(|n| **n % 2 == 0) // keep the even ones
    .map(|n| n * 2) // double each one
    .collect(); // build a new Vec
println!("{:?}", out);
let total: i32 = data.iter().sum();
```

`|n| ...` is a closure like a Python lambda.
`filter` gives `&&i32` here, so we write the `**n`.

3 ways to go over a `Vec`
1. `iter()` `&T` -> Read only. The `Vec` stays
2. `iter_mut()` `&mut T` -> Change the items in place
3. `into_iter()` `T` -> Take the items. The `Vec` is moved.

```rust
let mut nums = vec![1, 2, 3];
for n in nums.iter_mut() { *n *= 10 }; // [10, 20, 30]
for n in nums.into_iter() { println!("{n}"); }
// println!("{:?}", nums) // error E0382: borrow of moved value
```
