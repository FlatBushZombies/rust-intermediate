fn main() {
    let prices = vec![3.50, 9.90, 12.20, 4.9900, 6.00];

    let total: f64 = prices.iter()
    .filter(|p| **p > 5.0)
    .fold(0.0, |acc, p| acc + p);

    println!("Total over $5 {}", total);

    let formatted: Vec<String> = prices.iter()
    .map(|p| format!("${:.2}", p))
    .collect();

    println!("{:?}", formatted);

    let label = String::from("price report");

    let print_label = || println!("{}", label);

    print_label();
    print_label();
    print_label();

    let mut counter = 0;

    let mut increment = || { counter += 1; println!("counter: {}", counter);};

    increment();
    increment();

    let data = String::from("one-time payload");

    let consume = move || data;
    let recovered = consume();

    println!("recovered: {}", recovered);
}
