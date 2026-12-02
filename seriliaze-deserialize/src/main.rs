use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]

struct Setting {
    theme: String,
    max_items: u32,
}

fn main() -> Result<(), serde_json::Error> {
    let settings = Setting {
        theme: "dark".to_string(),
        max_items: 50,
    };

    let json = serde_json::to_string(&settings)?;
    println!("Serialized settings: {}", json);

    let parsed: Setting = serde_json::from_str(&json)?;
    println!("Deserialized settings: {:?}", parsed);
    Ok(())

}
