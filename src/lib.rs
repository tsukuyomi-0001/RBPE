//! A from-scratch Rust prototype for byte-level byte pair encoding.
//!
//! RBPE learns adjacent byte-pair merges from training text, applies the
//! merges to encode text, and reverses the merge history to decode token IDs.

use std::string::FromUtf8Error;

use rustc_hash::FxHashMap;

struct Pair {
    pair: Vec<usize>,
    key: usize
}

pub struct BytePairEncoding {
    vocab_size: usize,
    vocab: FxHashMap<usize, Vec<usize>>,
    pairs: Vec<Pair>,
}

impl BytePairEncoding {
    pub fn new(vocab_size: usize) -> Self {
        let vocab: FxHashMap<usize, Vec<usize>> = (0..256).map(|i| (i, vec![i])).collect();
        let pairs = Vec::new();
        
        Self {
            vocab_size,
            vocab,
            pairs,
        }
    }

    fn convert_string_2_bytes(&self, data: &str) -> Vec<usize> {
        data.as_bytes()
            .iter().copied()
            .map(usize::from).collect()
    }

    fn most_frequent_pair(&self, data: &[usize]) -> Option<Vec<usize>> /* Option<(u16, u16)> */ {
        let mut counts: FxHashMap<(usize, usize), usize> = FxHashMap::default();

        for pair in data.windows(2) {
            *counts.entry((pair[0], pair[1])).or_default() += 1;
        }
        
        counts
            .into_iter()
            .max_by_key(|&(pair, count)| (count, pair))
            .map(|(pair, _)| vec![pair.0, pair.1])
    }
    
    fn replace_pair_in_string(&self, data: Vec<usize>, pair: &[usize], replace_by: usize) -> Vec<usize>{
        let mut index = 0;
        let mut new_data = Vec::new();
        if data.len() == 0 { return new_data; }
    
        while index + 1 < data.len() {
           
           if pair == [data[index], data[index+1]] {
               new_data.push(replace_by);
               index += 2;
               continue;
           }
           new_data.push(data[index]);
           index += 1;
       }
       new_data.push(data[data.len()-1]);

       new_data
    }

    fn rev_replace_pair_in_string(&self, data: Vec<usize>, pair: &[usize], replace_for: usize) -> Vec<usize>{
        let mut new_data = Vec::new();

        for token in data {
            if token == replace_for {
                new_data.extend(pair);
                continue;
            }
            new_data.push(token)
        }

       new_data
    }
    
    pub fn train(&mut self, data: &str) -> Result<(), String> {
        let mut data_bytes: Vec<usize> = self.convert_string_2_bytes(data);
        let vocab_len = self.vocab.len();
        let vocab_size = self.vocab_size;

        for index in vocab_len..vocab_size {
            let pair = match self.most_frequent_pair(&data_bytes) {
                Some(value) => value,
                None => return Err("Error Occured while finding Most Frequent Pair; it returned None".to_string())
            };
            data_bytes = self.replace_pair_in_string(data_bytes, &pair, index);
            self.pairs.push(Pair { pair: pair.clone(), key: index });
            self.vocab.insert(index, pair);
        }

        Ok(())
    }

    pub fn encode(&self, text: &str) -> Vec<usize> {
        let mut data_bytes: Vec<usize> = self.convert_string_2_bytes(text);
        for pair in &self.pairs {
            data_bytes = self.replace_pair_in_string(data_bytes, &pair.pair, pair.key);
        }

        data_bytes
    }

    pub fn decode(&self, mut data: Vec<usize>) -> Result<String, FromUtf8Error> {
        for pair in self.pairs.iter().rev() {
            data = self.rev_replace_pair_in_string(data, &pair.pair, pair.key);
        }

        let data: Vec<u8> = data.iter().map(|token| match u8::try_from(*token) { Ok(value) => value, Err(e) => panic!("value usize convert to u8 cause error:\n{e}") } ).collect();
        String::from_utf8(data)
    }
}