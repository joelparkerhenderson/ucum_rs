//! Parse quantities from the standard input,
//! and prints them on the standard output,
//! in a format that is also UCUM compliant.

use std::error::Error;
use ucum::prelude::*;

fn main() -> Result<(), Box<dyn Error>> {
    let system = UnitSystem::<f64>::default();
    let stdin = std::io::stdin();
    let mut buffer = String::new();
    while stdin.read_line(&mut buffer)? != 0 {
        let line = buffer.trim_end_matches(['\r', '\n']);
        match system.parse(line) {
            Ok(q) => println!("{:#}", q),
            Err(e) => eprintln!("PARSE ERROR: {}", e),
        }
        buffer.clear();
    }
    Ok(())
}
