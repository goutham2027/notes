fn main() {
    // let score = 72;
    // let result = if score > 50 { "pass" } else { "fail" };
    // println!("{result}")

    //     let mut count = 0;
    //     let found = loop {
    //         count += 1;
    //         if count == 10 {
    //             break count * 2;
    //         }
    //         println!("count: {count}")
    //     };
    //
    //     println!("{found}");

    // Ex-1 - part1
    // 1.  Use loop to find the first power of 2 over 1000. Start with let mut power = 1; and double it in each pass.
    // 2.  Use break with a value. Save the result in first_big.
    // 3.  Print first power of 2 over 1000: 1024.
    // let mut power = 1;
    // let result = loop {
    //     power *= 2;
    //     if power > 1000 {
    //         break power;
    //     }
    // };
    // println!("first power of 2 over 1000: {result}");

    // Ex-1 - part2
    // let mut grade;
    // for s in [30, 50, 99] {
    //     if s >= 90 {
    //         grade = "A"
    //     } else if s >= 50 {
    //         grade = "B"
    //     } else {
    //         grade = "C"
    //     }
    //     println!("{s}: {grade}")
    // }

    // for s in [30, 50, 99] {
    //     let grade = if s >= 90 {
    //         "A"
    //     } else if s >= 50 {
    //         "B"
    //     } else {
    //         "C"
    //     };
    //     println!("{s}: {grade}")
    // }

    // ex-2: collatz rule: if n is even, divide by 2
    // if n is odd make it 3 * n + 1
    // Repeat until n is 1
    //     let n = 6;
    //     println!("Collatz steps for n={n} is {}", collatz_steps(n));
    //
    //     let n = 27;
    //     println!("Collatz steps for n={n} is {}", collatz_steps(n));
    //
    //     let n = 0;
    //     println!("Collatz steps for n={n} is {}", collatz_steps(n));

    // ex-3 Fibonacci series
    // The Fibonacci numbers are 0, 1, 1, 2, 3, 5, 8, and so on.
    // Each number is the sum of the two numbers before it.
    let n = 0;
    println!("fib({n}) = {}", fib(n));

    let n = 1;
    println!("fib({n}) = {}", fib(n));

    let n = 50;
    println!("fib({n}) = {}", fib(n));

    // let n = 100;
    // cargo run --release will give the answer modulo 2^64
    // instead of an error
    // println!("fib({n}) = {}", fib(n));

    for i in 0..=9 {
        print!("{} ", fib(i));
    }
}

fn fib(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }

    if n == 1 {
        return 1;
    }

    let mut a: u64 = 0;
    let mut b: u64 = 1;
    let mut temp: u64 = a + b;

    for _ in 1..n {
        temp = a + b;
        a = b;
        b = temp;
    }

    temp
}

fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 && n != 0 {
        if n % 2 == 0 {
            n = n / 2;
        } else {
            n = 3 * n + 1;
        }
        steps += 1;
    }
    steps
}
