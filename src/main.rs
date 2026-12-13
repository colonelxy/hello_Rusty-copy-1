fn main() -> Result<(), Box<dyn std::error::Error>> {
    let big: u64 = 30;
    let small = u8::try_from(big)?;
    println!("{}", small);
    Ok(())
}
