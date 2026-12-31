use std::collections::HashMap;

pub struct Tokenizer {
  pub merges: HashMap<(u32, u32), u32>,
  pub vocab: Vec<Vec<u8>>,
}

impl Tokenizer {
  pub fn train(text: &str, vocab_size: usize) -> Self {
    let mut vocab = Vec::new();
    for b in 0..=255u8 {
      vocab.push(vec![b]);
    }

    let mut merges = HashMap::new();

    let mut ids = Vec::new();
    for b in text.bytes() {
      ids.push(b as u32);
    }

    for new_id in 256..vocab_size as u32 {
      if ids.len() < 2 {
        break;
      }

      let mut counts: HashMap<(u32, u32), usize> = HashMap::new();
      for i in 0..ids.len() - 1 {
        let pair = (ids[i], ids[i + 1]);
        if let Some(count) = counts.get_mut(&pair) {
          *count += 1;
        } else {
          counts.insert(pair, 1);
        }
      }

      let mut best_pair = (0, 0);
      let mut best_count = 0;
      for (&pair, &count) in &counts {
        if count > best_count || (count == best_count && pair > best_pair) {
          best_count = count;
          best_pair = pair;
        }
      }

      ids = Self::merge(&ids, best_pair, new_id);
      merges.insert(best_pair, new_id);

      let mut bytes = vocab[best_pair.0 as usize].clone();
      for &b in &vocab[best_pair.1 as usize] {
        bytes.push(b);
      }
      vocab.push(bytes);
    }

    Self { merges, vocab }
  }

  fn merge(ids: &[u32], pair: (u32, u32), new_id: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < ids.len() {
      if i + 1 < ids.len() && (ids[i], ids[i + 1]) == pair {
        out.push(new_id);
        i += 2;
      } else {
        out.push(ids[i]);
        i += 1;
      }
    }
    out
  }

  pub fn encode(&self, text: &str) -> Vec<u32> {
    let mut ids = Vec::new();
    for b in text.bytes() {
      ids.push(b as u32);
    }

    while ids.len() >= 2 {
      let mut best_pair = None;
      let mut best_id = u32::MAX;

      for i in 0..ids.len() - 1 {
        let pair = (ids[i], ids[i + 1]);
        if let Some(&id) = self.merges.get(&pair) {
          if id < best_id {
            best_id = id;
            best_pair = Some(pair);
          }
        }
      }

      match best_pair {
        Some(pair) => ids = Self::merge(&ids, pair, best_id),
        None => break,
      }
    }

    ids
  }

  pub fn decode(&self, ids: &[u32]) -> String {
    let mut bytes = Vec::new();
    for &id in ids {
      for &b in &self.vocab[id as usize] {
        bytes.push(b);
      }
    }
    String::from_utf8_lossy(&bytes).into_owned()
  }
}
