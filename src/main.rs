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
    BList(Vec<BValue>),
    BNoValue,
}
use BValue::{BString, BInt, BList, BNoValue};

fn bvalue_to_string(val: BValue) -> String {
    match val {
        BString(s) => format!("\"{s}\""),
        BInt(i) => format!("{i}"),
        BList(v) => {
            let mut s = String::new();
            s += "[";
            let mut atleast_one = false;
            for value in v {
                s +=  bvalue_to_string(value).as_str();
                s += ",";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }
            
            s += "]";
            s
        },
        BNoValue => String::new(),
    }
}

fn decode_string(encoded: &str) -> (&str, BValue) {
    let Some(len_idx) = encoded.find(":") else {
        return (encoded, BNoValue);
    };

    let Some(len_str) = encoded.get(0..len_idx) else {
        return (encoded, BNoValue);
    };

    let Ok(len) = len_str.parse::<usize>() else {
        return (encoded, BNoValue);
    };

    let start = len_idx+1; 
    let end = start + len;
    let Some(val) = encoded.get(start..end) else {
        return (encoded, BNoValue);
    };
    let remaining = match encoded.get(end..) {
        Some(r) => r,
        None => "",
    };

    (remaining, BValue::BString(val.into()))
}

fn decode_int(encoded: &str) -> (&str, BValue) {
    let Some(e_idx) = encoded.find('e') else {
        return (encoded, BNoValue);
    };

    let Some(int_str) = encoded.get(1..e_idx) else {
        return (encoded, BNoValue);
    };

    let Ok(int_val) = int_str.parse::<i64>() else {
        return (encoded, BNoValue);
    };

    let remaining = match encoded.get(e_idx+1..) {
        Some(r) => r,
        None => "",
    };

    (remaining, BInt(int_val))
}

fn is_e(remaining: &str) -> bool {
    remaining.get(0..1).unwrap_or("XYZ") == "e"
}

fn decode_list(encoded: &str) -> (&str, BValue) {
    let Some(list_str) = encoded.get(1..) else {
        return (encoded, BNoValue)
    };

    let mut remaining = list_str;
    let mut saw_no_value = false;
    let mut v = Vec::new();
    while !remaining.is_empty() && !saw_no_value  {
        let (rem, val) =  decode_value(remaining);
        match val {
            BNoValue =>{ 
                saw_no_value = true; 
            },
            _ => {
                remaining = rem;
                v.push(val);
            },
        }
    }
    
    if is_e(remaining) {
        (remaining.get(1..).unwrap(), BList(v))
    } else {
        (encoded, BNoValue)
    }

}

fn decode_value(encoded: &str) -> (&str, BValue) {
    let Some(ch) = encoded.chars().next() else {
        return (encoded, BNoValue);
    };

    if ch.is_digit(10) {
        decode_string(encoded)
    } else if ch == 'i' {
        decode_int(encoded)
    } 
    else if ch == 'l' {
        decode_list(encoded)
    }  
    else {
        (encoded, BNoValue)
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
        let (remaining, decoded_value) = decode_value(encoded_value);

        println!("{}", bvalue_to_string(decoded_value));
        /*
        match decoded_value {
            BString(s) => println!("\"{s}\""),
            BInt(num) => println!("{num}"),
            BList(v) => println!("{v:?}"),
            BNoValue => println!("Failed to decode: {encoded_value}, rem: X{remaining}X"),
        }
        */
    } else {
        println!("unknown command: {}", args[1])
    }
}

