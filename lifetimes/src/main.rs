fn main() {
    let _result = longest("rust", "rustecean");
    println!("longest: {}", _result);

    let owner = String::from("configmaster");
    let cfg = Config {
        name: &owner,
    };
    println!("{}", cfg.name);
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() {
        a
    }
    else {
        b
    }
}

struct Config<'a> {
    name: &'a str,

}