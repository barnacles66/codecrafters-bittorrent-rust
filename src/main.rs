#![allow(dead_code)]
use std::env;

// Available if you need it!
// use serde_bencode

/*
#[allow(dead_code)]
fn decode_bencoded_value(encoded_value: &str) -> serde_json::Value {
    // If encoded_value starts with a digit, it's a number
    if encoded_value.chars().next().unwrap().is_ascii_digit() {
        // Example: "5:hello" -> "hello"
        let colon_index = encoded_value.find(':').unwrap();
        let number_string = &encoded_value[..colon_index];
        let number = number_string.parse::<usize>().unwrap();
        let string = &encoded_value[colon_index + 1..colon_index + 1 + number];
        serde_json::Value::String(string.to_string())
    } else {
        panic!("Unhandled encoded value: {}", encoded_value)
    }
}
*/

#[derive(Debug)]
enum BValue {
    BString(String),
    BInt(i64),
}
use BValue::{BString, BInt};

fn decode_bencoded_value(encoded_value: &str) -> Option<BValue> {
    let Some(ch) = encoded_value.chars().next() else {
        return None;
    };

    if ch.is_digit(10) {
        let Some(len_idx) = encoded_value.find(":") else {
            return None;
        };

        let Some(len_str) = encoded_value.get(0..len_idx) else {
            return None;
        };

        let Ok(len) = len_str.parse::<usize>() else {
            return None;
        };

        let Some(val) = encoded_value.get(len_idx+1..len_idx+1+len) else {
            return None;
        };

        /*
        println!("Len: {len}");
        println!("Len_idx: {len_idx}");
        println!("val: {val}");
        */

        return Some(BValue::BString(val.into()));
    }

    match ch {
        'i' => {
            let Some(e_idx) = encoded_value.find('e') else {
                return None;
            };

            let Some(int_str) = encoded_value.get(1..e_idx) else {
                return None;
            };

            let Ok(int_val) = int_str.parse::<i64>() else {
                return None;
            };

            return Some(BValue::BInt(int_val));
        },
        _ => return None,
    }

}

// Usage: your_program.sh decode "<encoded_value>"
fn main() {
    let args: Vec<String> = env::args().collect();
    let command = &args[1];

    if command == "decode" {
        // You can use print statements as follows for debugging, they'll be visible when running tests.
        eprintln!("Logs from your program will appear here!");

        //TODO: Uncomment the code below to pass the first stage
        let encoded_value = &args[2];
        let Some(decoded_value) = decode_bencoded_value(encoded_value) else {
            println!("Failed to decode: {encoded_value}");
            return;
        };

        match decoded_value {
            BString(s) => println!("\"{s}\""),
            BInt(num) => println!("{num}")
        }
    } else {
        println!("unknown command: {}", args[1])
    }
}
