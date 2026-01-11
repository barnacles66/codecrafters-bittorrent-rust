#![allow(dead_code)]
use std::env;
use std::fs::OpenOptions;
use std::io::prelude::*;

use sha::sha1::Sha1;
use sha::utils::{Digest, DigestExt};

struct BDictValue {
    dict: Vec<(String, BValue)>,
    done: bool,
}

struct BListValue {
    list: Vec<BValue>,
    done: bool,
}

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
}

use BValue::{BBytes, BDict, BInt, BList, BNoValue, BString};

fn bvalue_to_string(val: &BValue) -> String {
    match val {
        BString(s) => format!("\"{s}\""),
        BBytes(v) => format!("{} bytes", v.len()),
        BInt(i) => format!("{i}"),
        BList((v, _done)) => {
            let mut s = String::new();
            s += "[";
            let mut atleast_one = false;
            for value in v {
                s += bvalue_to_string(value).as_str();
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
                s += bvalue_to_string(value).as_str();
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

fn bvalue_to_string_02(val: &BValue) -> String {
    match val {
        BString(s) => format!("{s}"),
        BBytes(v) => format!("{} bytes", v.len()),
        BInt(i) => format!("{i}"),
        BList((v, _done)) => {
            let mut s = String::new();
            s += "[";
            let mut atleast_one = false;
            for value in v {
                s += bvalue_to_string(value).as_str();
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
                s += bvalue_to_string(value).as_str();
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

fn bvalue_to_string_03(val: BValue, n_tabs: &mut i32) -> String {
    match val {
        BString(s) => format!("{s}"),
        BBytes(v) => format!("{} bytes", v.len()),
        BInt(i) => format!("{i}"),
        BList((v, _done)) => {
            let mut s = String::new();
            //         s += "[";
            //    let mut atleast_one = false;
            *n_tabs += 1;
            for value in v {
                s += "\n";
                for _ in 0..*n_tabs {
                    s += "  ";
                }
                s += "- ";
                s += bvalue_to_string_03(value, n_tabs).as_str();
                //       atleast_one = true
            }
            *n_tabs -= 1;
            /*
            if atleast_one {
                s.pop(); //last comma
            }
            */

            //        s += "]";
            s
        }
        BDict((d, _done)) => {
            //format!("{d:?}")
            let mut s = String::new();
            s += "{";
            let mut atleast_one = false;
            for (key, value) in d {
                s += format!("\"{key}\":").as_str();
                s += bvalue_to_string_03(value, n_tabs).as_str();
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

fn bvalue_to_string_pretty(val: &BValue) -> String {
    match val {
        BString(s) => format!("\"{s}\""),
        BBytes(_v) => format!("Bytes..."),
        BInt(i) => format!("{i}"),
        BList((v, _done)) => {
            let mut s = String::new();
            s += "[\n";
            let mut atleast_one = false;
            for value in v {
                s += bvalue_to_string(value).as_str();
                s += ",\n";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }

            s += "]\n";
            s
        }
        BDict((d, _done)) => {
            //format!("{d:?}")
            let mut s = String::new();
            s += "{\n";
            let mut atleast_one = false;
            for (key, value) in d {
                s += format!("\"{key}\":").as_str();
                s += bvalue_to_string(value).as_str();
                s += ",\n";
                atleast_one = true
            }
            if atleast_one {
                s.pop(); //last comma
            }

            s += "}\n";
            s
        }
        BNoValue => String::new(),
    }
}

fn decode_length(encoded: &str) -> Option<(usize, usize)> {
    let Some(len_idx) = encoded.find(":") else {
        return None;
    };

    let Some(len_str) = encoded.get(0..len_idx) else {
        return None;
    };

    let Ok(len) = len_str.parse::<usize>() else {
        return None;
    };

    Some((len_idx, len))
}

fn decode_string(encoded: &str) -> (&str, BValue) {
    let Some((len_idx, len)) = decode_length(encoded) else {
        return (encoded, BNoValue);
    };

    let start = len_idx + 1;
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

    let remaining = match encoded.get(e_idx + 1..) {
        Some(r) => r,
        None => "",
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

fn is_e(remaining: &str) -> bool {
    remaining.get(0..1).unwrap_or("XYZ") == "e"
}

fn decode_list<'a>(encoded: &'a str, encoded_bytes: &Vec<u8>) -> (&'a str, BValue) {
    let Some(list_str) = encoded.get(1..) else {
        return (encoded, BNoValue);
    };

    let mut remaining = list_str;
    let mut saw_no_value = false;
    let mut v = Vec::new();
    while !remaining.is_empty() && !saw_no_value {
        let (rem, val) = decode_value(remaining, encoded_bytes);
        match val {
            BNoValue => {
                saw_no_value = true;
            }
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

fn decode_dict<'a>(encoded: &'a str, encoded_bytes: &Vec<u8>) -> (&'a str, BValue) {
    let Some(dict_str) = encoded.get(1..) else {
        return (encoded, BNoValue);
    };

    let mut remaining = dict_str;
    let mut saw_no_value = false;
    let mut v = Vec::new();

    while !remaining.is_empty() && !saw_no_value {
        let mut remaining_02 = remaining;
        let (rem, bkey) = decode_value(remaining_02, encoded_bytes);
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

        let (rem, value) = decode_value(remaining_02, encoded_bytes);
        if !value.is_no_value() {
            remaining_02 = rem;
            remaining = remaining_02;
            v.push((key, value));
            continue;
        }

        if key != "pieces" {
            saw_no_value = true;
            continue;
        }

        let Some((len_idx, len)) = decode_length(remaining_02) else {
            saw_no_value = true;
            continue;
        };

        let Some(remaining_02) = remaining_02.get(len_idx + 1..) else {
            saw_no_value = true;
            continue;
        };
        let mut remaining_02_vec = Vec::from(remaining_02.to_string());

        let mut encoded_bytes_all = Vec::<u8>::new();
        encoded_bytes_all.append(&mut remaining_02_vec);
        encoded_bytes_all.append(&mut encoded_bytes.clone());

        let Some(pieces_bytes) = encoded_bytes_all.get(..len) else {
            saw_no_value = true;
            continue;
        };
        
        let pieces_value = BValue::BBytes(pieces_bytes.to_vec());
        v.push((key, pieces_value));

        let Some(remaining_bytes_02) = encoded_bytes_all.get(len+1..) else {
            saw_no_value = true;
            continue;
        };
        //println!("Remaining bytes: {}", remaining_bytes_02.len());

        let mut remaining_03 = match str::from_utf8(remaining_bytes_02) {
            Ok(s) => s,
            Err(e) => {
                println!("from_utf8(): {e}");
                ""
            }
        };
        //println!("remaining_03: {}", remaining_03);

        let mut saw_no_value_02 = false;
        while !remaining_03.is_empty() && !saw_no_value_02 {
            let mut remaining_04 = remaining_03;
            let (rem, bkey) = decode_value(remaining_04, encoded_bytes);
            let key = match bkey {
                BString(key) => {
                    remaining_04 = rem;
                    key
                }
                _ => {
                    saw_no_value_02 = true;
                    //println!("Got nooooo key");
                    //println!("Got BNoValue - key");
                    continue;
                }
            };
            //println!("key-02: {key}");

            let (rem, value) = decode_value(remaining_04, encoded_bytes);
            if value.is_no_value() {
                //println!("Got nooooo value");
                saw_no_value_02 = true;
                continue;
            }
            //println!("value-02: {}", bvalue_to_string(value.clone()));

            remaining_04 = rem;
            remaining_03 = remaining_04;
            v.push((key, value));
        }

        saw_no_value = true;
    }

    let done;
    if is_e(remaining) {
        done = true;
        remaining = remaining.get(1..).unwrap();
    } else {
        done = false;
        //println!("Marking dict as not done!");
    }

    (remaining, BDict((v, done)))
}

fn decode_value<'a>(encoded: &'a str, encoded_bytes: &Vec<u8>) -> (&'a str, BValue) {
    let Some(ch) = encoded.chars().next() else {
        return (encoded, BNoValue);
    };

    if ch.is_digit(10) {
        decode_string(encoded)
    } else if ch == 'i' {
        decode_int(encoded)
    } else if ch == 'l' {
        decode_list(encoded, encoded_bytes)
    } else if ch == 'd' {
        decode_dict(encoded, encoded_bytes)
    } else {
        (encoded, BNoValue)
    }
}

fn read_torrent_file(torrent_file: &str) -> Option<(String, Vec<u8>)> {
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
        let encoded_bytes = Vec::<u8>::new();
        let (_remaining, decoded_value) = decode_value(encoded_value, &encoded_bytes);

        println!("{}", bvalue_to_string(&decoded_value));
    } else if command == "info" {
        let torrent_file = &args[2];

        let Some((first_chunk, remaining_bytes)) = read_torrent_file(torrent_file) else {
            return;
        };

        //println!("First chunk:");
        //println!("{first_chunk}XYZ");

        let (_remaining, value) = decode_value(first_chunk.as_str(), &remaining_bytes);
        if value.is_no_value() {
            println!("Failed to parse torrent file. Exiting");
            return;
        }

        //value.print();

        let _s = bvalue_to_string(&value);
        //println!("Decoded: {s}");

        let value_02 = value.clone();

        let BDict((torrent_dict, _done)) = value else {
            println!("Torrent file isn't a dictionary. Exiting.");
            return;
        };

        for (key, value) in torrent_dict.iter() {
            if key == "announce" {
                println!("Tracker URL: {}", bvalue_to_string_02(&value));
            } else if key == "info" {
                let BDict((info_dict, _done)) = value else {
                    continue;
                };

                for (key_02, value_02) in info_dict {
                    if key_02 == "length" {
                        println!("Length: {}", bvalue_to_string(value_02));
                    }
                }
            }
        }

        let Some(info_dict) = value_02.get_dict("info") else {
            println!("Failed to find info dictionary");
            return;
        };

        /*
fn write_git_obj(obj_vec: &Vec<u8>) -> Option<Sha1> {
    let mut sha1 = Sha1::default();
    sha1.digest(&obj_vec[..]);
        */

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
fn test_bvalue_to_string_03() {
    let encoded = "\
l\
i320e\
i5000e\
e";
    println!("{encoded}");
    let (_r, bv) = decode_value("li320ei5000eli345eli222ee", &Vec::new());

    let mut n_tabs = 0;
    println!("BValue:{}", bvalue_to_string_03(bv, &mut n_tabs));
}

#[test]
fn test_print() {
    let mut i = 1;
    let encoded = "i320e";
    let (_r, bval) = decode_value(encoded, &Vec::new());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!();
    println!("---");
    println!();
    i += 1;

    let encoded = "5:Hello";
    let (_r, bval) = decode_value(encoded, &Vec::new());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keyli320e5:Helloe4:name4:Johne";
    let (_r, bval) = decode_value(encoded, &Vec::new());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keylli320e5:Helloee4:name4:Johne";
    let (_r, bval) = decode_value(encoded, &Vec::new());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keylli320e5:Helloeli999eee4:name4:John4:Jackli600eee";
    let (_r, bval) = decode_value(encoded, &Vec::new());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:keylli320e5:Helloeli999eei853ee4:name4:John4:Jackli600eee";
    let (_r, bval) = decode_value(encoded, &Vec::new());
    println!("{i}. Encoded: {encoded}");
    bval.print();
    println!("---");
    println!();
    i += 1;

    let encoded = "d3:key5:value6:key_018:value_01e";
    let (_r, bval) = decode_value(encoded, &Vec::new());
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


