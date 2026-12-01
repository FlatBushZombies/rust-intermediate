use std::ops::Add;

#[derive (Clone, Copy)]
struct Money(f64);

trait Drawable {
    fn draw(&self) -> String;
    fn describe(&self) -> String {
        format!("this shape draws as: {}", self.draw())
    }
}

struct Circle;
struct Square;

impl Drawable for Circle {
    fn draw(&self) -> String {"o circle".to_string()}
}

impl Drawable for Square {
    fn draw(&self) -> String {"o square".to_string()}
}

fn render<T: Drawable> (item: &T) {
    println!("{}", item.draw());
}

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

fn main() {
    let shapes: Vec<Box<dyn Drawable >> = vec![Box::new(Circle), Box::new(Square)];

    for s in &shapes {
        println!("{}", s.draw());
        println!("{}", s.describe());
    }

    let c = Circle;
    render(&c);

    let price_a = Money(12.50);
    let price_b = Money(6.00);

    let total = price_a + price_b;

    println!( "{}", total.0)
}

