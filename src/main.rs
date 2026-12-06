use sha2::{Digest, Sha256};
use std::io::{self, Write};

fn main() {
    let input = "Hello, World!";
    let target_zeros = 3;
    let prefix = "0".repeat(target_zeros);
    let mut number: u64 = 0;
    loop {
        let message = format!("{}{}", input, number);
        let mut hasher = Sha256::new();
        hasher.update(message.as_bytes());
        let result = hasher.finalize();
        let hash: String = result.iter().map(|byte| format!("{:02x}", byte)).collect();
        if hash.starts_with(&prefix) {
            println!("Found!");
            println!("String: {}", message);
            println!("Number: {}", number);
            println!("Hash:   {}", hash);
            break;
        }
        number += 1;
        if number % 1_000_000 == 0 {
            print!("\rChecked: {}", number);
            io::stdout().flush().unwrap();
        }
    }
}
