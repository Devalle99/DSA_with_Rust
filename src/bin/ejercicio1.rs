#[derive(Debug)]
pub struct Person {
    name: String,
    age: i32,
    children: i32,
    fave_color: Color,
}

#[derive(Debug)]
pub enum Color {
    Red(String),
    Green,
    Blue,
}

#[derive(Debug)]
pub enum Dimensions {
    TwoD(f64, f64),
    ThreeD(f64, f64, f64),
}

impl Person {
    pub fn print(self) -> String {
        format!(
            "name = {}, age = {}, has {} children",
            self.name, self.age, self.children
        )
    }
}

fn main() {
    let p = Person {
        name: "matt".to_string(),
        age: 35,
        children: 4,
        fave_color: Color::Red("red".to_string()),
    };

    println!("Hello, people, from {:?}", p);

    // Variable color
    let c = Color::Red(", bro".to_string());
    // Match es como switch
    match c {
        Color::Red(s) => println!("It's red{}", s),
        Color::Green => println!("It's green"),
        Color::Blue => println!("It's blue"),
    }

    // Variable dimensiones
    let d = Dimensions::ThreeD(4.2, 3.1, 2.8);
    match d {
        Dimensions::ThreeD(x, y, z) => {
            println!("It's a 3D dimension with x = {}, y = {}, z = {}", x, y, z)
        }
        Dimensions::TwoD(x, y) => println!("It's a 2D dimension with x = {}, y = {}", x, y),
    }
}
