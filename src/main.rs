#![allow(dead_code)]
use std::env;
use std::fs::OpenOptions;
use std::io::prelude::*;

#[derive(Debug, Clone)]
enum BValue {
    BString(String),
    BBytes(Vec<u8>),
    BInt(i64),
    BList(Vec<BValue>),
    BDict(Vec<(String, BValue)>),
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

    fn print(&self, o: &mut String, n_tabs: &mut usize) {
        self.print_01(o, n_tabs);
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
            BList(l) => {
                *n_tabs += 1;
                a2s(o, format!("\n"));
                for i in 0..(*n_tabs -1){
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("List-start:{}", *n_tabs));
                *n_tabs += 1;
                let mut ended_with_newline = false;
                for item in l {
                    if !item.has_newline() && !ended_with_newline {
                        a2s(o, format!("\n"));
                    }
                    for i in 0..(*n_tabs -1){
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
                for i in 0..(*n_tabs -1){
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("List-end:{}\n", *n_tabs));
                *n_tabs -= 1;
            },
            BDict(d) => {
                *n_tabs += 1;
                a2s(o, format!("\n"));
                for i in 0..(*n_tabs -1){
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("Dict-start:{}", *n_tabs));
                *n_tabs += 1;
                let mut ended_with_newline = false;
                for (k, v) in d {
                    if !ended_with_newline {
                        a2s(o, format!("\n"));
                    }
                    for i in 0..(*n_tabs - 1) {
                        a2s(o, format!("{my_tab}"));
                    }
                    a2s(o, format!("{k}"));
                    a2s(o, format!(":"));
                    v.print_01(o, n_tabs);
                    match v {
                        BList(_) => {},
                        _ => a2s(o, format!("\n")),
                    }
                    //println!();
                }
                *n_tabs -= 1;
                if !ended_with_newline {
                    a2s(o, format!("\n"));
                }
                for i in 0..(*n_tabs -1){
                    a2s(o, format!("{my_tab}"));
                }
                a2s(o, format!("Dict-end:{}\n", *n_tabs));
                *n_tabs -= 1;
            },
            BNoValue => {}
        }
    }
}

use BValue::{BString, BBytes, BInt, BList, BDict, BNoValue};

fn bvalue_to_string(val: BValue) -> String {
    match val {
        BString(s) => format!("\"{s}\""),
        BBytes(v) => format!("{} bytes", v.len()),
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
        BBytes(v) => format!("{} bytes", v.len()),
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

fn bvalue_to_string_03(val: BValue, n_tabs: &mut i32) -> String {
    match val {
        BString(s) => format!("{s}"),
        BBytes(v) => format!("{} bytes", v.len()),
        BInt(i) => format!("{i}"),
        BList(v) => {
            let mut s = String::new();
   //         s += "[";
            let mut atleast_one = false;
            *n_tabs += 1;
            for value in v {
                s += "\n";
                for _ in 0..*n_tabs {
                    s += "  ";
                }
                s += "- ";
                s +=  bvalue_to_string_03(value, n_tabs).as_str();
                atleast_one = true
            }
            *n_tabs -= 1;
            /*
            if atleast_one {
                s.pop(); //last comma
            }
            */
            
   //        s += "]";
            s

        },
        BDict(d) => {
            //format!("{d:?}")
            let mut s = String::new();
            s += "{";
            let mut atleast_one = false;
            for (key, value) in d {
                s += format!("\"{key}\":").as_str();
                s +=  bvalue_to_string_03(value, n_tabs).as_str();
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
        BBytes(_v) => format!("Bytes..."),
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
    /*
    let Some(len_idx) = encoded.find(":") else {
        return (encoded, BNoValue);
    };

    let Some(len_str) = encoded.get(0..len_idx) else {
        return (encoded, BNoValue);
    };

    let Ok(len) = len_str.parse::<usize>() else {
        return (encoded, BNoValue);
    };
    */

    let Some((len_idx, len)) = decode_length(encoded) else {
        return (encoded, BNoValue);
    };

    let start = len_idx+1; 
    let end = start + len;
    let Some(val) = encoded.get(start..end) else {
        return (encoded, BNoValue);
    };
    let remaining = match encoded.get(end..) {
        Some(r) => r,
        None => {
            ""
        },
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

    let mut plen = false;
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
                //println!("Got BNoValue - key");
                continue;
            },
        };

        let (rem, value) =  decode_value(remaining_02);
        match value {
            BNoValue =>{ 
                saw_no_value = true; 
                println!("Got BNoValue - value. Key: {key}");
                continue;
                //break;
            },
            _ => {
                remaining_02 = rem;
            },
        }
        remaining = remaining_02;
        if key == "piece length" {
            println!("Here: {key}-{value:?}");
            plen = true;

        }
        v.push((key, value))
    }

    if is_e(remaining) {
        if plen {
            println!("Skipping e");
        }
        remaining = remaining.get(1..).unwrap();
    } else {
        if plen {
            println!("Didn't find e. Remaining: X{remaining}X");
        }
    }

    (remaining, BDict(v))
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

fn read_torrent_file(torrent_file: &str) -> Option<(String, Vec<u8>)>  {
    let mut f = match OpenOptions::new().read(true).open(torrent_file) {
        Ok(f) => f,
        Err(e) => {
            println!("Failed to open torrent file: {torrent_file}: {e}");
            return None;
        }
    };

    let mut buf = Vec::new();
    let len = match f.read_to_end(&mut buf) {
        Ok(l) => l,
        Err(e) => {
            println!("Failed to read file: {e}");
            return None;
        }
    };

    let mut len_calc = 0;
    for chunk in buf.utf8_chunks() {
        let valid_part = chunk.valid();
        len_calc += valid_part.len();
        /*
        if !valid_part.is_empty() {
            println!("Chunk: valid={}", chunk.valid());
        }
        */

        let invalid_part = chunk.invalid();
        len_calc += invalid_part.len();
        /*
        if !invalid_part.is_empty() {
            println!("Chunk: invalid={:?}", chunk.invalid());
        }
        */
    }
    println!("Calculated length: {len_calc}");
    println!("File size: {len}");

    let Some(utf8_chunk) = buf.utf8_chunks().next() else {
        println!("Couldn't read the initial text part");
        return None;
    };

    Some((utf8_chunk.valid().to_string(), buf))
}

/* pass the top-level dictionary. add pieces_length and pieces to it */
fn add_pieces(torrent_dict: &mut BValue, first_chunk: &String, mut remaining: &str, mut buf: Vec<u8>) {

    /* pieces */
    let (remaining_02, pieces_val) = decode_string(remaining);
    let BValue::BString(pieces) = pieces_val else {
        return;
    };
    remaining = remaining_02;
    if pieces != "pieces" {
        println!("Next bvalue isn't pieces. Returning.");
        return;
    } 

    /* length */
    let Some((len_idx, len)) = decode_length(remaining_02) else {
        return;
    };
    let Some(remaining_02) = remaining_02.get(len_idx+1..) else {
        return;
    };
    remaining = remaining_02;
    println!("1234-remaining: Y{remaining}Y");


    let mut second_buf = Vec::new();
    second_buf.append(&mut Vec::from(remaining.to_string()));
    let Some(after_first_chunk) = buf.get(first_chunk.len()..) else {
        return;
    };
    let mut buf_02 = after_first_chunk.to_vec();
    second_buf.append(&mut buf_02);
    println!("Second-buf-length: {}", second_buf.len());

    let Some(pieces_value) = second_buf.get(..len) else {
        return;
    };
    let pieces_value_02 = BValue::BBytes(pieces_value.to_vec());
    println!("Found pieces value.");
    let Some(remaining_02) = second_buf.get(len..) else {
        return;
    };
    println!("Remaining bytes: {}", remaining_02.len());

    match str::from_utf8(remaining_02) {
        Ok(s) => println!("s: {s}"),
        Err(e) => println!("from_utf8(): {e}"),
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
        let (_remaining, decoded_value) = decode_value(encoded_value);

        println!("{}", bvalue_to_string(decoded_value));
    } else if command == "info"{
        let torrent_file = &args[2];

        let Some((first_chunk, buf)) = read_torrent_file(torrent_file) else {
            return;
        };

        //println!("First chunk:");
        //println!("{first_chunk}XYZ");

        let (remaining, mut value) = decode_value(first_chunk.as_str());

        println!("first-chunk-len: {}", first_chunk.len());

        println!("Result of decode: ");
        let mut n_tabs = 0;
        let mut output = String::new();
        value.print(&mut output, &mut n_tabs);

        add_pieces(&mut value, &first_chunk, remaining, buf);


        //let mut n_tabs = 0;
        //let s = bvalue_to_string_03(value.clone(), &mut n_tabs);
        //println!("{s}");
        let s = bvalue_to_string(value.clone());
        //println!("Decoded: {s}");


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

#[test]
fn test_bvalue_to_string_03() {
    let encoded = "\
l\
i320e\
i5000e\
e";
    println!("{encoded}");
    let (_r, bv) = decode_value("li320ei5000eli345eli222ee");

    let mut n_tabs = 0;
    println!("BValue:{}", bvalue_to_string_03(bv, &mut n_tabs));
}

#[test]
fn test_print() {
    let mut i = 1;
    let mut n_tabs = 0_usize;
    let encoded = "i320e";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    let mut output = String::new();
    bval.print(&mut output, &mut n_tabs);
    println!();
    println!("---");
    println!();
    i += 1;
    output.clear();

    let encoded = "5:Hello";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    bval.print(&mut output, &mut n_tabs);
    println!();
    println!("---");
    println!();
    i += 1;
    output.clear();

    let encoded = "d3:keyli320e5:Helloe4:name4:Johne";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    bval.print(&mut output, &mut n_tabs);
    println!("---");
    println!();
    i += 1;
    output.clear();

    let encoded = "d3:keylli320e5:Helloee4:name4:Johne";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    bval.print(&mut output, &mut n_tabs);
    println!("---");
    println!();
    i += 1;
    output.clear();

    let encoded = "d3:keylli320e5:Helloeli999eee4:name4:John4:Jackli600eee";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    bval.print(&mut output, &mut n_tabs);
    println!("---");
    println!();
    i += 1;
    output.clear();

    let encoded = "d3:keylli320e5:Helloeli999eei853ee4:name4:John4:Jackli600eee";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    bval.print(&mut output, &mut n_tabs);
    println!("---");
    println!();
    i += 1;
    output.clear();

    let encoded = "d3:key5:value6:key_018:value_01e";
    let (_r, bval) = decode_value(encoded);
    println!("{i}. Encoded: {encoded}");
    bval.print(&mut output, &mut n_tabs);
    println!("---");
    println!();
    i += 1;
    output.clear();
}
