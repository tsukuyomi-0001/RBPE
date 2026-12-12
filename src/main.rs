// use rustc_hash::FxHashMap;
use std::fs;
use std::process;

use bbpe::BytePairEncoding;

fn main() {
    let mut byte_pair_encoding = BytePairEncoding::new(300);
    let contents = match fs::read_to_string("/home/blankstare/Desktop/nmv1/tokenizer/dataset.txt") {
        Ok(value) => value,
        Err(e) => {
            eprintln!("Problem occured reading the file\nError:\n{e}");
            process::exit(1);
        }
    };

    if let Err(value) = byte_pair_encoding.train(&contents) {
        eprintln!("Error Ocurred while training Byte Pair Encoder...\nError: {value}")
    }

    let encoding = byte_pair_encoding.encode("rust!");
    println!("Encoding: {:#?}", encoding);

    let decoding = byte_pair_encoding.decode(encoding);
    if let Ok(value) = decoding {
        println!("Decoding: {:#?}", value);
    }
}