pub struct Stepper {
    curr: i32,
    step: i32,
    max: i32,
}

impl Iterator for Stepper {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        if self.curr >= self.max {
            return None;
        }
        let res = self.curr;
        self.curr += self.step;
        Some(res)
    }
}

fn main() {
    // Regular loops
    let mut n = 0;
    while n < 10 {
        n += 1;
        println!("While loop, {}!", n);
    }

    for i in 0..10 {
        println!("For loop {}", i);
    }

    // # Custom loops
    // ## Custom loop 1
    let mut st1 = Stepper {
        curr: 2,
        step: 3,
        max: 15,
    };

    loop {
        match st1.next() {
            Some(v) => println!("Custom match loop {}", v),
            None => break,
        }
    }

    // ## Custom loop 2
    let mut st2 = Stepper {
        curr: 2,
        step: 3,
        max: 15,
    };

    while let Some(n) = st2.next() {
        println!("Custom while loop, {}!", n);
    }

    // ## Custom loop 3
    let st3 = Stepper {
        curr: 5,
        step: 10,
        max: 50,
    };

    for i in st3 {
        println!("Custom for loop {}", i);
    }

    println!("All done");
}
