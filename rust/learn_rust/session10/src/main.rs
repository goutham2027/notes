use std::collections::HashMap;

fn main() {
    // let mut v = vec![10, 20, 30];
    // v.push(40);
    // println!("{}", v[1]); // 20. Index out of range
    // println!("{:?}", v.get(9)); // None. get never panics
    // println!("{:?}", v.pop()); // Some(40)
    // println!("{:?}", v[10]); // Index out of range

    //     let mut ages: HashMap<String, u32> = HashMap::new();
    //     ages.insert("Ann".to_string(), 30);
    //     println!("{:?}", ages.get("Ann")); // Some(30)
    //     println!("{:?}", ages.get("Zed")); // None
    //
    //     let mut counts: HashMap<char, u32> = HashMap::new();
    //     for c in "hello".chars() {
    //         *counts.entry(c).or_insert(0) += 1;
    //     }
    //
    //     println!("{}", counts[&'l']);

    //     let data = vec![1, 2, 3, 4, 5, 6];
    //     let out: Vec<i32> = data
    //         .iter() // go over the items
    //         .filter(|n| **n % 2 == 0) // keep the even ones
    //         .map(|n| n * 2) // double each one
    //         .collect(); // build a new Vec
    //     println!("{:?}", out);
    //     let total: i32 = data.iter().sum();
    //     println!("{}", total);

    // let mut nums = vec![1, 2, 3];
    // for n in nums.iter_mut() {
    //     *n *= 10
    // } // [10, 20, 30]
    // println!("{:?}", nums);
    // for n in nums.into_iter() {
    //     println!("{n}");
    // }
    // println!("{:?}", nums);

    // Ex-1
    // 1.  Make let mut v = vec![3, 8, 12, 5];.
    // 2.  Add the number 20 at the end.
    // 3.  Print the item at index 1.
    // 4.  Print v.get(9) with {:?}. Tell what you see.
    // 5.  Remove the last item with pop. Print it.
    let mut v = vec![3, 8, 12, 5];
    v.push(20);
    println!("{}", v[1]);
    println!("{:?}", v.get(9));
    let i = v.pop();
    println!("{:?}", i);

    // let mut x = vec![3];
    // let i = x.pop();
    // println!("{:?}", i);
    // let i = x.pop();
    // println!("{:?}", i);

    // ex-2
    //     1.  Make an empty HashMap<&str, u32>.
    //     2.  Go over text.split_whitespace(). Use entry and or_insert(0) to add 1 for each word.
    //     3.  Print each word and its count.
    let text = "the cat saw the dog and the cat ran";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    println!("{:?}", counts);

    // to print in an order
    // Vector of tuples
    let mut list: Vec<(&str, u32)> = counts.into_iter().collect();
    // sorts by largest first
    // if the counts are same then sort alphabetically
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{:?}", list);

    // ex-3
    // 1.  Make let data = vec![1, 2, 3, 4, 5, 6];.
    // 2.  With iter, filter, map, and collect: make a Vec<i32> of the doubled even numbers. Print it.
    // 3.  With iter and sum: print the total of data.
    // 4.  Make let mut nums = vec![1, 2, 3];. Multiply each item by 10 with iter_mut. Print nums.
    // 5.  Go over nums with into_iter. Then try to print nums again. Read the compiler error.
    let data = vec![1, 2, 3, 4, 5, 6];
    // why **n?
    // iter() already gives &i32
    // so filter gives &&i32
    // each * removes one &. So **n is the number
    let doubled: Vec<i32> = data
        .iter()
        .filter(|n| **n % 2 == 0)
        .map(|n| n * 2)
        .collect();
    println!("{:?}", doubled);

    let mut nums = vec![1, 2, 3];
    for n in nums.iter_mut() {
        *n *= 10;
    }
    println!("{:?}", nums);

    for n in nums.into_iter() {
        println!("{n}");
    }
    // println!("{:?}", nums); // borrow of moved value nums
}
