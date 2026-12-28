mod hashing;
use hashing::hash_object;
use std::fs;
fn main() {
    let file_path = String::from(r"src\poem.txt");
    let contents: Vec<u8> = fs::read(file_path).expect("Failed to read from file");
    let hash = hash_object("blob", &contents);
    println!("Hash String: {hash}");
}
