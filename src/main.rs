use std::convert::TryFrom;

fn main() {
    let big: u64 = 30;
    let small = u8::try_from(big)?;
    if let Ok(small) = small {
        println!("{}", small);
    }
}
