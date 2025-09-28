use std::io::{self, Read};
use yush_core::Blobs;

fn main() -> anyhow::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let blob: Blobs = toml::from_str(&input)?;
    let result = serde_json::to_string(&blob)?;
    println!("{result}");
    Ok(())
}
