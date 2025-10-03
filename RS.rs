use std::fs::File;
use std::io::{BufReader, Read};
use sha2::{Sha256, Digest};
use std::env;

fn main() {
    for arg in env::args().skip(1) {
        let file = File::open(&arg).expect("Cannot open file");
        let mut reader = BufReader::new(file);
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 1024];

        while let Ok(n) = reader.read(&mut buffer) {
            if n == 0 { break; }
            hasher.update(&buffer[..n]);
        }

        let result = hasher.finalize();
        println!("{}: {:x}", arg, result);
    }
}
