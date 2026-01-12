#![allow(dead_code)]
use std::env;
use std::fs::OpenOptions;
use std::io::prelude::*;
use std::string::ToString;

use sha::sha1::Sha1;
use sha::utils::{Digest, DigestExt};

#[derive(Debug, Clone)]
enum BValue {
    BString(String),
    BBytes(Vec<u8>),
    BInt(i64),
    BList((Vec<BValue>, bool)),
    BDict((Vec<(String, BValue)>, bool)),
    BNoValue,
}

fn a2s(output: &mut String, rhs: String) {
    output.push_str(rhs.as_str());
}

impl BValue {
    fn has_newline(&self) -> bool {
        match self {
            BList(_) => true,
            BDict(_) => true,
            _ => false,
        }
    }

    fn print(&self) {
        let mut o = String::new();
        let mut n_tabs = 0;
        self.print_01(&mut o, &mut n_tabs);
        let mut o_02 = String::new();
        for line in o.lines() {
            if line.is_empty() {
                continue;
            }

            if !line.contains(|c: char| c.is_alphanumeric()) {
                continue;
            }

            o_02.push_str(&line);
            o_02.push('\n');
        }
        print!("{o_02}");
    }

    fn print_01(&self, o: &mut String, n_tabs: &mut usize) {
        let my_tab = "  ";
        match self {
            BString(s) => a2s(o, format!("{s}")),
            BBytes(v) => a2s(o, format!("{} bytes", v.len())),
            BInt(i) => a2s(o, format!("{i}")),
            BList((l, _done)) => {
                *n_tabs += 1;
                a2s(o, format!("\n"));
                for _ in 0..(*n_tabs - 1) {
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("List-start:{}", *n_tabs));
                *n_tabs += 1;
                let mut ended_with_newline = false;
                for item in l {
                    if !item.has_newline() && !ended_with_newline {
                        a2s(o, format!("\n"));
                    }
                    for _ in 0..(*n_tabs - 1) {
                        a2s(o, format!("{my_tab}"));
                    }
                    if !item.has_newline() {
                        a2s(o, format!("{my_tab}"));
                    }
                    item.print_01(o, n_tabs);
                    ended_with_newline = item.has_newline();
                }
                *n_tabs -= 1;
                if !ended_with_newline {
                    a2s(o, format!("\n"));
                }
                for _ in 0..(*n_tabs - 1) {
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("List-end:{}\n", *n_tabs));
                *n_tabs -= 1;
            }
            BDict((d, _done)) => {
                *n_tabs += 1;
                a2s(o, format!("\n"));
                for _ in 0..(*n_tabs - 1) {
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("Dict-start:{}", *n_tabs));
                *n_tabs += 1;
                let mut ended_with_newline = false;
                for (k, v) in d {
                    if !ended_with_newline {
                        a2s(o, format!("\n"));
                    }
                    for _ in 0..(*n_tabs - 1) {
                        a2s(o, format!("{my_tab}"));
                    }
                    a2s(o, format!("{k}"));
                    a2s(o, format!(":"));
                    v.print_01(o, n_tabs);
                    match v {
                        BList(_) => {}
                        _ => a2s(o, format!("\n")),
                    }
                    ended_with_newline = v.has_newline();
                    //println!();
                }
                *n_tabs -= 1;
                if !ended_with_newline {
                    a2s(o, format!("\n"));
                }
                for _ in 0..(*n_tabs - 1) {
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("Dict-end:{}\n", *n_tabs));
                *n_tabs -= 1;
            }
            BNoValue => {}
        }
    }

    fn is_no_value(&self) -> bool {
        match self {
            BNoValue => true,
            _ => false,
        }
    }

    fn is_dict(&self) -> bool {
        match self {
            BDict(_) => true,
            _ => false,
        }
    }

    fn get_dict(& self, name: &str) -> Option<BValue> {
        match self {
            BString(_) => None,
            BBytes(_) => None,
            BInt(_) => None,
            BList(_) => None,
            BDict((d, _done)) => { 
                for (k, v) in d  {
                    if k == name && v.is_dict() {
                        return Some(v.clone());
                    }
                }
                None
            },
            BNoValue => None,
        }
    }

    fn without_quotes(&self) -> String {
        match self {
            BString(with_quotes) => {
                let Some(s_01) = with_quotes.strip_prefix("\"") else {
                    return with_quotes.clone();
                };
                let Some(s_02) = s_01.strip_suffix("\"") else {
                    return with_quotes.clone();
                };
                s_02.to_string()
            },
            _ => self.to_string(),
        }
    }
}

impl ToString for BValue {
    fn to_string(&self) -> String {
        match self {
            BString(s) => format!("\"{s}\""),
            BBytes(v) => format!("{} bytes", v.len()),
            BInt(i) => format!("{i}"),
            BList((v, _done)) => {
                let mut s = String::new();
                s += "[";
                let mut atleast_one = false;
                for value in v {
                    s += value.to_string().as_str();
                    s += ",";
                    atleast_one = true
                }
                if atleast_one {
                    s.pop(); //last comma
                }

                s += "]";
                s
            }
            BDict((d, _done)) => {
                //format!("{d:?}")
                let mut s = String::new();
                s += "{";
                let mut atleast_one = false;
                for (key, value) in d {
                    s += format!("\"{key}\":").as_str();
                    s += value.to_string().as_str();
                    s += ",";
                    atleast_one = true
                }
                if atleast_one {
                    s.pop(); //last comma
                }

                s += "}";
                s
            }
            BNoValue => String::new(),
    }
    }
}

use BValue::{BBytes, BDict, BInt, BList, BNoValue, BString};

fn decode_string(encoded: &[u8]) -> (&[u8], BValue) {
    let Some(len_idx) = encoded.iter().position(|e| *e == b':') else {
        return (encoded, BNoValue);
    };

    let Some(len_slice) = encoded.get(0..len_idx) else {
        return (encoded, BNoValue);
    };

    let Ok(len_str) = str::from_utf8(len_slice) else {
        return (encoded, BNoValue);
    };

    let Ok(len) = len_str.parse::<usize>() else {
        return (encoded, BNoValue);
    };

    let start = len_idx + 1;
    let end = start + len;

    let Some(val_slice) = encoded.get(start..end) else {
        return (encoded, BNoValue);
    };

    let bv = match str::from_utf8(val_slice) {
        Ok(val_str) => BString(val_str.to_string()),
        Err(_e) =>  BBytes(val_slice.to_vec()),
        
    };

    let Some(remaining) = encoded.get(end..) else {
        println!("Couldn't get remaining");
        return (encoded, BNoValue);
    };

    (remaining, bv)
}

fn decode_int(encoded: &[u8]) -> (&[u8], BValue) {
    let Some(e_idx) = encoded.iter().position(|e| *e == b'e') else {
        println!("Didn't find e");
        return (encoded, BNoValue);
    };

    let Some(int_slice) = encoded.get(1..e_idx) else {
        println!("Couldn't get int-slice");
        return (encoded, BNoValue);
    };

    let Ok(int_str) = str::from_utf8(int_slice) else {
        println!("Couldn't get int-str");
        return (encoded, BNoValue);
    };

    let Ok(int_val) = int_str.parse::<i64>() else {
        println!("Couldn't parse int-str: {int_str}");
        return (encoded, BNoValue);
    };

    let Some(remaining) = encoded.get(e_idx + 1..) else {
        println!("Couldn't get remaining");
        return (encoded, BNoValue);
    };

    (remaining, BInt(int_val))
}

fn encode_string(to_encode: &str, write_to: &mut Vec<u8>) {
    let encoded = format!("{}:{to_encode}", to_encode.len());
    let _ = write_to.write(encoded.as_bytes());
}

fn encode_bytes(to_encode: &Vec<u8>, write_to: &mut Vec<u8>) {
    let encoded_01 = format!("{}:", to_encode.len());
    let _ = write_to.write(encoded_01.as_bytes());
    let _ = write_to.write(&to_encode);
}

fn encode_int(to_encode: i64, write_to: &mut Vec<u8>) {
    let encoded = format!("i{to_encode}e");
    let _ = write_to.write(encoded.as_bytes());

}

fn encode_list(to_encode: &Vec<BValue>, write_to: &mut Vec<u8>) {
    let header = format!("l");
    let _ = write_to.write(header.as_bytes());

    for bv in to_encode {
        encode_value(bv, write_to);
    }

    let footer = format!("e");
    let _ = write_to.write(footer.as_bytes());
}

fn encode_dict(to_encode: &Vec<(String, BValue)>, write_to: &mut Vec<u8>) {
    let header = format!("d");
    let _ = write_to.write(header.as_bytes());

    for (k, v) in to_encode {
        encode_string(k.as_str(), write_to);
        encode_value(v, write_to);
    }

    let footer = format!("e");
    let _ = write_to.write(footer.as_bytes());
}

fn encode_value(value: &BValue, write_to: &mut Vec<u8>) {
    match value {
        BString(s) => encode_string(s.as_str(), write_to),
        BBytes(v) => encode_bytes(&v, write_to),
        BInt(i) => encode_int(*i, write_to),
        BList((v, _b)) => encode_list(v, write_to),
        BDict((v, _b)) => encode_dict(v, write_to),
        BNoValue => {},
    }
}

fn is_e(remaining: &[u8]) -> bool {
    remaining.get(0..1).unwrap_or(b"XYZ") == b"e"
}

fn decode_list(encoded: &[u8]) -> (&[u8], BValue) {
    let Some(list_slice) = encoded.get(1..) else {
        return (encoded, BNoValue);
    };

    let mut remaining = list_slice;
    let mut saw_no_value = false;
    let mut v = Vec::new();
    while !remaining.is_empty() && !saw_no_value {
        let (rem, val) = decode_value(remaining);
        match val {
            BNoValue => saw_no_value = true,
            _ => {
                remaining = rem;
                v.push(val);
            }
        }
    }

    let mut done = false;
    if is_e(remaining) {
        remaining = remaining.get(1..).unwrap();
        done = true;
    }

    (remaining, BList((v, done)))
}

fn is_colon(remaining: &str) -> bool {
    remaining.get(0..1).unwrap_or("XYZ") == ":"
}

fn decode_dict(encoded: &[u8]) -> (&[u8], BValue) {
    let Some(dict_slice) = encoded.get(1..) else {
        return (encoded, BNoValue);
    };

    let mut remaining = dict_slice;
    let mut saw_no_value = false;
    let mut v = Vec::new();

    while !remaining.is_empty() && !saw_no_value {
        let mut remaining_02 = remaining;
        let (rem, bkey) = decode_value(remaining_02);
        let key = match bkey {
            BString(key) => {
                remaining_02 = rem;
                key
            }
            _ => {
                saw_no_value = true;
                //println!("Got BNoValue - key");
                continue;
            }
        };

        let (rem, value) = decode_value(remaining_02);
        if value.is_no_value() {
            if key == "pieces" {
                println!("decode_dict_02(): Found pieces key");
            }
            saw_no_value = true;
            continue;
        }

        remaining_02 = rem;
        remaining = remaining_02;
        v.push((key, value));
    }

    let mut done = false;
    if is_e(remaining) {
        remaining = remaining.get(1..).unwrap();
        done = true;
    }

    (remaining, BDict((v, done)))
}

fn decode_value(encoded: &[u8]) -> (&[u8], BValue) {
    let Some(b) = encoded.iter().next() else {
        return (encoded, BNoValue);
    };

    if b.is_ascii_digit() {
        decode_string(encoded)
    } else if *b == b'i' {
        decode_int(encoded)
    } else if *b == b'l' {
        decode_list(encoded) 
    } else if *b == b'd' {
        decode_dict(encoded)
    } else {
        (encoded, BNoValue)
    }

}

fn read_torrent_file(torrent_file: &str) -> Option<Vec<u8>> {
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

    return Some(buf);

    /*
    let mut len_calc = 0;
    for chunk in buf.utf8_chunks() {
        let valid_part = chunk.valid();
        len_calc += valid_part.len();

        let invalid_part = chunk.invalid();
        len_calc += invalid_part.len();
    }
    */
    //eprintln!("Calculated length: {len_calc}");
    //eprintln!("File size: {len}");

    /*
    let Some(utf8_chunk) = buf.utf8_chunks().next() else {
        println!("Couldn't read the initial text part");
        return None;
    };

    let beginning_string = utf8_chunk.valid().to_string();

    let remaining_bytes = match buf.get(beginning_string.len()..) {
        Some(after_beginning_string) => after_beginning_string.to_vec(),
        None => Vec::new(),
    };

    Some((beginning_string, remaining_bytes))
    */
}

fn print_piece_hashes(value: &BValue) {
    let BBytes(v) = value else {
        return;
    };

    println!("Piece Hashes:");
    let n_pieces = v.len()/20;
    let mut start = 0;
    let mut end = 0;
    for i in 0..n_pieces {
        let end = start + 20; 
        let Some(hash_bin) = v.get(start..end) else {
            break;
        };
        start = end;
        println!("{}", hex::encode(hash_bin));
    }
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
        let (_remaining, decoded_value) = decode_value(encoded_value.as_bytes());

        println!("{}", decoded_value.to_string());
    } else if command == "info" {
        let torrent_file = &args[2];

        let Some(full_file) = read_torrent_file(torrent_file) else {
            return;
        };


        let (_rem, value) = decode_value(&full_file);
        //value.print();

        let value_02 = value.clone();

        let BDict((torrent_dict, _done)) = value else {
            println!("Torrent file isn't a dictionary. Exiting.");
            return;
        };

        for (key, value) in torrent_dict.iter() {
            if key == "announce" {
                println!("Tracker URL: {}", value.without_quotes());
            } else if key == "info" {
                let BDict((info_dict, _done)) = value else {
                    continue;
                };

                for (key_02, value_02) in info_dict {
                    if key_02 == "piece length" {
                        println!("Piece Length: {}", value_02.to_string());
                    } else if key_02 == "length" {
                        println!("Length: {}", value_02.to_string());
                    } else if key_02 == "pieces" {
                        print_piece_hashes(value_02);
                    }
                }
            }
        }

        let Some(info_dict) = value_02.get_dict("info") else {
            println!("Failed to find info dictionary");
            return;
        };

        let mut sha1_obj = Sha1::default();

        let mut buff = Vec::<u8>::new();
        encode_value(&info_dict, &mut buff);
        sha1_obj.digest(&buff[..]);
        let hash_string = sha1_obj.to_hex();
        println!("Info Hash: {hash_string}");

    } else {
        println!("unknown command: {}", args[1])
    }
}

#[test]
fn test_to_string() {
    let encoded = "\
l\
i320e\
i5000e\
e";
    println!("{encoded}");
    let (_r, bv) = decode_value("li320ei5000eli345eli222ee".as_bytes());

    println!("BValue:{}", bv.to_string());
}

#[test]
fn test_print() {
    let mut i = 1;
    let encoded = "i320e";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!();
    println!("---");
    println!();
    i += 1;

    let encoded = "5:Hello";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keyli320e5:Helloe4:name4:Johne";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keylli320e5:Helloee4:name4:Johne";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keylli320e5:Helloeli999eee4:name4:John4:Jackli600eee";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keylli320e5:Helloeli999eei853ee4:name4:John4:Jackli600eee";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:key5:value6:key_018:value_01e";
    let (_r, bval) = decode_value(encoded.as_bytes());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    //i += 1;
}

#[test]
fn test_encode_string() {
    let mut buff = Vec::<u8>::new();
    let s = "Hello world!";
    encode_string(s, &mut buff);
    assert_eq!(String::from_utf8(buff).unwrap(), "12:Hello world!".to_string());
}

#[test]
fn test_encode_bytes() {
    let mut buff = Vec::<u8>::new();
    let v:Vec<u8> = vec![25, 33, 33, 225, 133, 1, 2, 9];
    encode_bytes(&v, &mut buff);
    let mut output = Vec::from(format!("{}:", v.len()).as_bytes());
    v.iter().for_each(|b| output.push(*b));
    assert_eq!(buff, output);
}

#[test]
fn test_encode_int() {
    let mut buff = Vec::<u8>::new();
    let i = 5031;
    encode_int(i, &mut buff);
    assert_eq!(String::from_utf8(buff).unwrap(), "i5031e".to_string());
}

#[test]
fn test_encode_list() {
    let mut buff = Vec::<u8>::new();

    let bv = BInt(500);
    let bv_02 = BString("Hello".to_string());
    let mut v = Vec::<BValue>::new();
    v.push(bv);
    v.push(bv_02);

    encode_list(&v, &mut buff);
    assert_eq!(String::from_utf8(buff).unwrap(),
        "li500e5:Helloe".to_string());

    let mut buff = Vec::<u8>::new();
    let v_02 = v.clone();
    let bv_03 = BList((v_02, true));
    v.push(bv_03);

    encode_list(&v, &mut buff);
    assert_eq!(String::from_utf8(buff).unwrap(),
        "li500e5:Helloli500e5:Helloee".to_string())
}

#[test] 
fn test_dict() {
    let mut buff = Vec::<u8>::new();

    let mut v = Vec::<(String, BValue)>::new();
    let bv = BInt(896);
    v.push(("first".to_string(), bv));
    let bv = BString("Hello".to_string());
    v.push(("second".to_string(), bv));

    encode_dict(&v, &mut buff);
    assert_eq!(String::from_utf8(buff).unwrap(),
        "d5:firsti896e6:second5:Helloe".to_string());
}


