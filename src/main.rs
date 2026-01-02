#![allow(dead_code)]
use std::env;
use std::fs::OpenOptions;
use std::io::prelude::*;

#[derive(Debug)]
enum BValue {
    BString(String),
    BInt(i64),
    BList(Vec<BValue>),
    BDict(Vec<(String, BValue)>),
    BNoValue,
}
use BValue::{BString, BInt, BList, BDict, BNoValue};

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
        BDict(d) => {
            //format!("{d:?}")
            let mut s = String::new();
            s += "{";
            let mut atleast_one = false;
            for (key, value) in d {
                s += format!("\"{key}\":").as_str();
                s +=  bvalue_to_string(value).as_str();
                s += ",";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }
            
            s += "}";
            s
        },
        BNoValue => String::new(),
    }
}

fn bvalue_to_string_02(val: BValue) -> String {
    match val {
        BString(s) => format!("{s}"),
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
        BDict(d) => {
            //format!("{d:?}")
            let mut s = String::new();
            s += "{";
            let mut atleast_one = false;
            for (key, value) in d {
                s += format!("\"{key}\":").as_str();
                s +=  bvalue_to_string(value).as_str();
                s += ",";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }
            
            s += "}";
            s
        },
        BNoValue => String::new(),
    }
}

fn bvalue_to_string_pretty(val: BValue) -> String {
    match val {
        BString(s) => format!("\"{s}\""),
        BInt(i) => format!("{i}"),
        BList(v) => {
            let mut s = String::new();
            s += "[\n";
            let mut atleast_one = false;
            for value in v {
                s +=  bvalue_to_string(value).as_str();
                s += ",\n";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }
            
            s += "]\n";
            s
        },
        BDict(d) => {
            //format!("{d:?}")
            let mut s = String::new();
            s += "{\n";
            let mut atleast_one = false;
            for (key, value) in d {
                s += format!("\"{key}\":").as_str();
                s +=  bvalue_to_string(value).as_str();
                s += ",\n";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }
            
            s += "}\n";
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
        remaining = remaining.get(1..).unwrap();
    }

    (remaining, BList(v))
    
        /*
    if is_e(remaining) {
        (remaining.get(1..).unwrap(), BList(v))
    } else {
        (encoded, BNoValue)
    }
        */

}

fn is_colon(remaining: &str) -> bool {
    remaining.get(0..1).unwrap_or("XYZ") == ":"
}

fn decode_dict(encoded: &str) -> (&str, BValue) {
    let Some(dict_str) = encoded.get(1..) else {
        return (encoded, BNoValue)
    };

    let mut remaining = dict_str;
    let mut saw_no_value = false;
    let mut v = Vec::new();

    while !remaining.is_empty() && !saw_no_value  {
        let mut remaining_02 = remaining;
        let (rem, bkey) =  decode_value(remaining_02);
        let key = match bkey {
            BString(key) => {
                remaining_02 = rem;
                key
            },
            _ =>{ 
                saw_no_value = true; 
                continue;
            },
        };

        let (rem, value) =  decode_value(remaining_02);
        match value {
            BNoValue =>{ 
                saw_no_value = true; 
                continue;
            },
            _ => {
                remaining_02 = rem;
            },
        }
        remaining = remaining_02;
        v.push((key, value))
    }

    if is_e(remaining) {
        remaining = remaining.get(1..).unwrap();
    }

    (remaining, BDict(v))

        /*
    if is_e(remaining) {
        (remaining.get(1..).unwrap(), BDict(v))
    } else {
        (encoded, BNoValue)
    }
        */

//    (encoded, BDict(v))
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
    } else if ch == 'd' {
        decode_dict(encoded)
    }
    else {
        (encoded, BNoValue)
    }

}

fn read_torrent_file(torrent_file: &str) -> Option<String> {
    let mut f = match OpenOptions::new().read(true).open(torrent_file) {
        Ok(f) => f,
        Err(e) => {
            println!("Failed to open torrent file: {torrent_file}: {e}");
            return None;
        }
    };

    let mut buf = Vec::new();
    let _len = match f.read_to_end(&mut buf) {
        Ok(l) => l,
        Err(e) => {
            println!("Failed to read file: {e}");
            return None;
        }
    };

    let Some(utf8_chunk) = buf.utf8_chunks().next() else {
        println!("Couldn't read the initial text part");
        return None;
    };

    Some(utf8_chunk.valid().to_string())
}

// Usage: your_program.sh decode "<encoded_value>"
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        println!("Too few arguments. Exiting.");
        return;
    }

    let command = &args[1];

    if command == "decode" {
        let encoded_value = &args[2];
        let (_remaining, decoded_value) = decode_value(encoded_value);

        println!("{}", bvalue_to_string(decoded_value));
    } else if command == "info"{
        let torrent_file = &args[2];

        let Some(first_chunk) = read_torrent_file(torrent_file) else {
            return;
        };

        let (_remaining, value) = decode_value(first_chunk.as_str());

        let BDict(torrent_dict) = value else {
            println!("Torrent file isn't a dictionary. Exiting.");
            return;
        };

        for (key, value) in torrent_dict {
            if key == "announce" {
                println!("Tracker URL: {}", bvalue_to_string_02(value));
            } else if key == "info" {
               let BDict(info_dict) = value else {
                   continue;
               };

               for (key_02, value_02) in info_dict {
                   if key_02 == "length" {
                       println!("Length: {}", bvalue_to_string(value_02));
                   }
               }
            }
        }

    } else {
        println!("unknown command: {}", args[1])
    }
}

