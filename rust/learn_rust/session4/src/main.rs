fn main() {
    //     let s1 = String::from("hello");
    //     // let s2 = s1; // this results in the error
    //     let s2 = s1.clone();
    //     println!("{s1} - {s2}");

    // let s = String::from("hello");
    // takes(s);
    // println!("{s}") // error

    // drops a variable at the end of the block of its owner
    // let a = "hello";
    // {
    //     let b = "world";
    //     println!("{a} {b}");
    // }
    // println!("after block {b}"); // b is dropped

    // exercises
    // let s = String::from("hello");
    // let s1 = s.clone();
    // takes(s);
    // takes(s.clone()) // this is other way of doing instead of cloning into a variable.
    // println!("{s1}");

    // let s = takes_and_gives_back(s); // new s hides the old s
    // println!("{}", s);

    // ex-2: copy or move
    //     let a = 5;
    //     let b = a;
    //     println!("{a} - {b}"); // copy
    //
    //     let p = (1, 2);
    //     let q = p;
    //     println!("{:?} - {:?}", p, q); // copy
    //
    //     let p = (1, String::from("a"));
    //     let q = p;
    //     println!("{:?} - {:?}", p, q); // move because tuple has different formats
    //
    //     let s1 = String::from("a");
    //     let s2 = s1;
    //     println!("{} - {}", s1, s2); // error, move

    // ex-3
    let (name, len) = length_and_back(String::from("Ferris"));
    println!("{name} has {len} letters");
}

fn takes(t: String) {
    println!("takes: {t}");
}

fn takes_and_gives_back(t: String) -> String {
    println!("got: {t}");
    t
}

fn length_and_back(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
    // (s, s.len())// this will return an error
}
