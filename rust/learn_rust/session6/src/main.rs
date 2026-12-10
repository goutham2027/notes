fn main() {
    // let arr = [1, 2, 3, 4, 5];
    // let part: &[i32] = &arr[1..4];
    // println!("length={}, 0th item={}", part.len(), part[0]);

    // let mut s = String::from("hello world");
    // let w = &s[..4]; // w borrows from s
    // s.clear(); // error: mutable borrow while w is in use.
    // already borrowed as immutable borrow.
    // println!("{w}");

    //     let t = String::from("héllo");
    //     println!("{}", t.len()); // 6 bytes
    //     println!("{}", t.chars().count()); // 5 letters
    //     println!("{}", &t[0..1]); // h
    //     // A slice must start and end at a letter boundary
    //     // println!("{}", &t[0..2]); // panic: not a char boundary
    //
    //     println!("{:?}", t.chars().nth(0)); // panic: not a char boundary

    // ex-1
    // 1.  Write a function first_word(s: &str) -> &str. It returns the part of s before the first space. If s has no space, it returns all of s.
    // 2.  Use for (i, c) in s.char_indices(). It gives the byte index and the letter.
    // 3.  Test it. Print each result between [ and ]:
    //     ◦ first_word("hello world") must give [hello].
    //     ◦ first_word("single") must give [single].
    //     ◦ first_word("") must give [].
    // 4.  Make let owned = String::from("big red fox");. Call first_word(&owned). The output must be [big].
    // 5.  Call first_word(&owned[4..]). The output must be [red].
    //     println!("{}", first_word("hello world"));
    //     println!("{}", first_word("single"));
    //     println!("{}", first_word(""));
    //
    //     let owned = String::from("big red fox");
    //     println!("{}", first_word(&owned));
    //
    //     println!("{}", first_word(&owned[4..]));

    // ex-2
    // 1.  Write a function sum(values: &[i32]) -> i32 that adds all values.
    // 2.  Make let arr = [1, 2, 3, 4, 5];. Print sum(&arr). The output must be 15.
    // 3.  Print sum(&arr[1..3]). The output must be 5.
    // 4.  Make let v = vec![7, 3, 9];. Print sum(&v). The output must be 19.
    // 5.  Write a function largest(values: &[i32]) -> i32. Print largest(&arr[..2]) (2) and largest(&v) (9).
    // let arr = [1, 2, 3, 4, 5];
    //     println!("{}", sum(&arr));
    //     println!("{}", sum(&arr[1..3]));
    //
    //     let v = vec![7, 3, 9];
    //     println!("{}", sum(&v));
    //
    //     println!("{}", largest(&arr[..2]));
    //     println!("{}", largest(&v));

    // ex-3
    // println!("{}", first_word("abc"));

    // we cannot borrrow s as mutable as it is borrowed as immuatable
    // let mut s = String::from("hello world");
    // let w = first_word(&s);
    // s.clear();
    // println!("{w}");

    // let t = String::from("héllo");
    // panic is raised
    // println!("{}", &t[0..2]);

    // Rust does not allow s[0] for a string, because a letter can use many bytes.
    // let s = String::from("hello world");
    // let c = s[0];
}

// fn first_word(s: &str) -> &str {
fn first_word(s: &String) -> &str {
    for (i, c) in s.char_indices() {
        if c == ' ' {
            return &s[..i];
        }
    }
    &s[..] // same as s
}

fn sum(values: &[i32]) -> i32 {
    let mut sum: i32 = 0;
    // i is &i32
    // rust allows i32 += &i32
    for i in values {
        sum += i;
    }
    sum
}

fn largest(values: &[i32]) -> i32 {
    let mut max = values[0];
    // &i is  a pattern. It takes the reference apart
    for &i in values {
        if i > max {
            max = i;
        }
    }
    max
}
