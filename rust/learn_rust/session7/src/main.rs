// ex-1
// 1.  Make a struct Rectangle with two u32 fields: width and height. Add #[derive(Debug)].
// 2.  In an impl block, write an associated function new(width: u32, height: u32) -> Rectangle.
// 3.  Add a method area(&self) -> u32.
// 4.  Add a method can_hold(&self, other: &Rectangle) -> bool. It is true if self is wider and higher than other.
// 5.  Add an associated function square(size: u32) -> Rectangle that makes a rectangle with the same width and height.
// 6.  In main, make a = 30 by 50, b = 10 by 40, and c = 60 by 45.
// 7.  Print a.area(). The output must be 1500.
// 8.  Print a.can_hold(&b) and a.can_hold(&c). The outputs must be true and false.
// 9.  Print Rectangle::square(4) with {:?} and its area. The output must be Rectangle { width: 4, height: 4 } 16.
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle {
            width: width,
            height: height,
        }
    }

    // this is only for reading
    fn area(&self) -> u32 {
        return self.height * self.width;
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }

    // 1.  Add a method scale(&mut self, factor: u32). It multiplies width and height by factor.
    // 2.  In main, make let mut m = Rectangle::new(2, 3);.
    // 3.  Call m.scale(3); and print m with {:?}. The output must be Rectangle { width: 6, height: 9 }.
    // 4.  Call m.scale(2); and print m and its area. The output must be Rectangle { width: 12, height: 18 } 216.
    // 5.  Change scale to take &self. Read the error. Put &mut self back.
    // 6.  Remove mut from let mut m. Read the error. Put mut back.
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    // ex-3
    // 1.  Add a method into_tuple(self) -> (u32, u32) that returns (self.width, self.height).
    // 2.  Call let t = m.into_tuple(); and print t with {:?}. The output must be (12, 18).
    // 3.  On the next line, print m.area(). Run it. Read the error. Find the line that says moved due to this method call.
    // 4.  Remove the use of m after the call.
    // 5.  Write one sentence for each form: when do you use &self, &mut self, and self?
    fn into_tuple(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

fn main() {
    // ex-1
    //     let a = Rectangle::new(30, 50);
    //     let b = Rectangle::new(10, 40);
    //     let c = Rectangle::new(60, 45);
    //
    //     println!("area of rectangle a: {}", a.area());
    //     println!("can a rectangle hold b: {}", a.can_hold(&b));
    //     println!("can a rectangle hold c: {}", a.can_hold(&c));
    //     let sq = Rectangle::square(4);
    //     println!("{:?}, area: {}", sq, sq.area());

    // ex-2
    //     let mut m = Rectangle::new(2, 3);
    //     m.scale(3);
    //     println!("{:?}", m);
    //
    //     m.scale(2);
    //     println!("{:?}, area: {}", m, m.area());

    let mut m = Rectangle::new(2, 3);
    m.scale(3);
    m.scale(2);
    let t = m.into_tuple();
    println!("{:?}", t);
    // println!("{}", m.area()); // error

    // let n = Rectangle::new(2, 3);
    // n.scale(2)// error
}
