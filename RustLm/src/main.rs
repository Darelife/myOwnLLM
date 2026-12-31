mod tokenizer;

use std::fs;
use tokenizer::Tokenizer;

fn main() {
  let text = fs::read_to_string("../Practice/wizardofoz.txt").expect("failed to read file");
  let tok = Tokenizer::train(&text, 1000);
  let ids = tok.encode(&text);

  println!(
    "bytes: {} -> tokens: {} ({:.2}x compression)",
    text.len(),
    ids.len(),
    text.len() as f64 / ids.len() as f64
  );
  assert_eq!(tok.decode(&ids), text);
  println!("round-trip OK!");
}
