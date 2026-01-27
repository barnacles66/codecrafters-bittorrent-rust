use std::io::prelude::*;

pub trait BValueMethods {
    fn is_no_value(&self) -> bool;
    fn is_dict(&self) -> bool;

    fn get_dict(& self, name: &str) -> Option<BValue>;
    fn without_quotes(&self) -> String;

    fn decode_value(encoded: &[u8]) -> (&[u8], BValue);
    fn decode_string(encoded: &[u8]) -> (&[u8], BValue);
    fn decode_int(encoded: &[u8]) -> (&[u8], BValue);
    fn decode_list(encoded: &[u8]) -> (&[u8], BValue);
    fn decode_dict(encoded: &[u8]) -> (&[u8], BValue);

    fn encode_value(value: &BValue, write_to: &mut Vec<u8>);
    fn encode_string(to_encode: &str, write_to: &mut Vec<u8>);
    fn encode_bytes(to_encode: &Vec<u8>, write_to: &mut Vec<u8>);
    fn encode_int(to_encode: i64, write_to: &mut Vec<u8>);
    fn encode_list(to_encode: &Vec<BValue>, write_to: &mut Vec<u8>);
    fn encode_dict(to_encode: &Vec<(String, BValue)>, write_to: &mut Vec<u8>);
}

#[derive(Debug, Clone)]
pub enum BValue {
    BString(String),
    BBytes(Vec<u8>),
    BInt(i64),
    BList((Vec<BValue>, bool)),
    BDict((Vec<(String, BValue)>, bool)),
    BNoValue,
}

impl BValueMethods for BValue {
    fn decode_value(encoded: &[u8]) -> (&[u8], BValue) {
        let Some(b) = encoded.iter().next() else {
            return (encoded, BNoValue);
        };

        if b.is_ascii_digit() {
            Self::decode_string(encoded)
        } else if *b == b'i' {
            Self::decode_int(encoded)
        } else if *b == b'l' {
            Self::decode_list(encoded) 
        } else if *b == b'd' {
            Self::decode_dict(encoded)
        } else {
            (encoded, BNoValue)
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
            Self::encode_value(bv, write_to);
        }

        let footer = format!("e");
        let _ = write_to.write(footer.as_bytes());
    }

    fn encode_dict(to_encode: &Vec<(String, BValue)>, write_to: &mut Vec<u8>) {
        let header = format!("d");
        let _ = write_to.write(header.as_bytes());

        for (k, v) in to_encode {
            Self::encode_string(k.as_str(), write_to);
            Self::encode_value(v, write_to);
        }

        let footer = format!("e");
        let _ = write_to.write(footer.as_bytes());
    }

    fn encode_value(value: &BValue, write_to: &mut Vec<u8>) {
        match value {
            BString(s) => Self::encode_string(s.as_str(), write_to),
            BBytes(v) => Self::encode_bytes(&v, write_to),
            BInt(i) => Self::encode_int(*i, write_to),
            BList((v, _b)) => Self::encode_list(v, write_to),
            BDict((v, _b)) => Self::encode_dict(v, write_to),
            BNoValue => {},
        }
    }


    fn decode_list(encoded: &[u8]) -> (&[u8], BValue) {
        let Some(list_slice) = encoded.get(1..) else {
            return (encoded, BNoValue);
        };

        let mut remaining = list_slice;
        let mut saw_no_value = false;
        let mut v = Vec::new();
        while !remaining.is_empty() && !saw_no_value {
            let (rem, val) = Self::decode_value(remaining);
            match val {
                BNoValue => saw_no_value = true,
                _ => {
                    remaining = rem;
                    v.push(val);
                }
            }
        }

        let mut done = false;
        if Self::is_e(remaining) {
            remaining = remaining.get(1..).unwrap();
            done = true;
        }

        (remaining, BList((v, done)))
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
            let (rem, bkey) = Self::decode_value(remaining_02);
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

            let (rem, value) = Self::decode_value(remaining_02);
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
        if Self::is_e(remaining) {
            remaining = remaining.get(1..).unwrap();
            done = true;
        }

        (remaining, BDict((v, done)))
    }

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

    pub fn print(&self) {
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

    fn is_e(remaining: &[u8]) -> bool {
        remaining.get(0..1).unwrap_or(b"XYZ") == b"e"
    }

    fn is_colon(remaining: &str) -> bool {
        remaining.get(0..1).unwrap_or("XYZ") == ":"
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
