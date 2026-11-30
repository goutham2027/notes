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
}
