fn main() {
    // ex-1
    // 1.  Write a function add_text(s: &mut String). It adds ", world" to the end of s with push_str.
    // 2.  In main, make let mut greeting = String::from("hello");.
    // 3.  Call add_text(&mut greeting); and print greeting. The output must be hello, world.
    // 4.  Call add_text a second time and print again. The output must be hello, world, world.
    // 5.  Remove mut from the let. Read the error. Put mut back.
    // 6.  Change the call to add_text(&greeting);. Read the error. Change it back.
    //     let mut greeting = String::from("hello");
    //     add_text(&mut greeting);
    //     println!("{greeting}");
    //
    //     add_text(&mut greeting);
    //     println!("{greeting}")

    // ex-2
    // 1.  Write a function length(s: &String) -> usize that returns s.len().
    // 2.  In main, make let name = String::from("Ferris");.
    // 3.  Print length(&name). The output must be 6.
    // 4.  Print name after that. It still works. In session 4, a call without a reference moved it.
    // 5.  Change the parameter to s: &str. Call length(&name) and length("literal"). Both must work. The outputs are 6 and 7.
    // 6.  Make let a = &name; and let b = &name;. Print both. This works, because you can have many &T.
    //     let name = String::from("Ferris");
    //     println!("{}", length(&name));
    //     println!("{}", length("literal"));
    //
    //     let a = &name;
    //     let b = &name;
    //     println!("a={}, b={}", a, b)

    // ex-3
    // the following returns error, because we have second mutable value
    // let mut s = String::from("a");
    // let r1 = &mut s;
    // let r2 = &mut s;
    // r1.push('x');
    // r2.push('y');

    // the following returns error
    // cannot borrow `s` as mutable because it is also borrowed as immutable
    // mutable borrow occurs here
    // let mut s = String::from("a");
    // let r1 = &s;
    // let r2 = &mut s;
    // r2.push('y');
    // println!("{r1}");
}

fn add_text(s: &mut String) {
    s.push_str(", world");
}

fn length(s: &str) -> usize {
    s.len()
}

// missing lifetime specifier
// this function's return type contains a borrowed value,
// but there is no value for it to be borrowed from
// lifetime - how long a reference is valid. Discussed further.
// fn dangle() -> &String {
//     let s = String::from("a");
//     &s
// }
