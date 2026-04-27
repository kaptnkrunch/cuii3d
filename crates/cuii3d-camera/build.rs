include!("../build_utils.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    check_layers()?;
    Ok(())
}
