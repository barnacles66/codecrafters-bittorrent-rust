#![allow(dead_code)]
use std::fs::{OpenOptions, DirBuilder};
use std::io::prelude::*;
use std::string::ToString;
use std::path::Path;

use std::net::Ipv4Addr;
use std::net::TcpStream;
use std::net::ToSocketAddrs;

use sha::sha1::Sha1;
use sha::utils::{Digest, DigestExt};

use url::Url;

use bytes::Bytes;

use clap::{Parser, Subcommand, Args};
use clap::error::ErrorKind::*;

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

fn handle_decode(encoded_value: &String) {
    let (_remaining, decoded_value) = BValue::decode_value(encoded_value.as_bytes());

    println!("{}", decoded_value.to_string());
}

struct Torrent {
    tracker_url: String,
    piece_length: i64,
    length: i64,
    info_hash: Vec::<u8>,
    pieces: Vec::<Vec::<u8>>,
    full_file: Vec::<u8>,
    decoded: BValue,
}

impl Torrent {

    fn new(torrent_file: &str) -> Option<Torrent> {
        let Some(full_file) = Self::read_torrent_file(torrent_file) else {
            return None;
        };

        let (_rem, value) = BValue::decode_value(&full_file);
        //value.print();

        let BDict((torrent_dict, _done)) = &value else {
            println!("Torrent file isn't a dictionary. Exiting.");
            return None;
        };

        let mut tracker_url = String::new();
        let mut piece_length = 0_i64;
        let mut length = 0_i64;
        let mut pieces = Vec::<Vec::<u8>>::new();

        for (key, value) in torrent_dict.iter() {
            if key == "announce" {
                tracker_url = value.without_quotes();
            } else if key == "info" {
                let BDict((info_dict, _done)) = value else {
                    continue;
                };

                for (key_02, value_02) in info_dict {
                    if key_02 == "piece length" {
                        match value_02 {
                            BInt(len) => piece_length = *len,
                            _ => continue,
                        }
                    } else if key_02 == "length" {
                        match value_02 {
                            BInt(len) => length = *len,
                            _ => continue,
                        }
                    } else if key_02 == "pieces" {
                        let BBytes(v) = value_02 else {
                            continue;
                        };

                        if v.len() % 20 != 0 {
                            println!("pieces value length is not a multiple of 20. Dropping it.");
                            continue;
                        }

                        let mut start = 0; 
                        let mut end = 20;
                        while let Some(next_piece) = v.get(start..end) {
                            pieces.push(next_piece.to_vec());
                            start = end;
                            end += 20;
                        }
                    }
                }
            }
        }

        let Some(info_dict) = value.get_dict("info") else {
            println!("Failed to find info dictionary");
            return None;
        };

        let mut sha1_obj = Sha1::default();
        let mut buff = Vec::<u8>::new();
        BValue::encode_value(&info_dict, &mut buff);
        sha1_obj.digest(&buff[..]);

        let info_hash = sha1_obj.to_bytes();
        
        Some(Self {
            tracker_url,
            piece_length,
            length,
            info_hash,
            pieces,
            full_file,
            decoded: value,
        })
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
    }

    fn print_piece_hashes(&self) {
        println!("Piece Hashes:");
        for piece in self.pieces.iter() {
            println!("{}", hex::encode(&piece));
        }
    }

    fn print(&self) {
        println!("Tracker URL: {}", self.tracker_url);
        println!("Length: {}", self.length);
        println!("Piece Length: {}", self.piece_length);
        println!("Info Hash: {}", hex::encode(&self.info_hash));
        self.print_piece_hashes();
    }
}

trait ReadInt: std::io::Read {
    fn read_u32(&mut self) -> Option<u32> {
        let mut u32_bytes = [0_u8;4];
        if let Err(e) = self.read_exact(&mut u32_bytes) {
            println!("Failed to read from TcpStream: {e}");
            return None;
        }
        let u32_num = u32::from_be_bytes(u32_bytes);

        Some(u32_num)
    }

    fn read_u16(&mut self) -> Option<u16> {
        let mut u16_bytes = [0_u8;2];
        if let Err(e) = self.read_exact(&mut u16_bytes) {
            println!("Failed to read from TcpStream: {e}");
            return None;
        }
        let u16_num = u16::from_be_bytes(u16_bytes);

        Some(u16_num)
    }

    fn read_u8(&mut self) -> Option<u8> {
        let mut u8_bytes = [0_u8;1];
        if let Err(e) = self.read_exact(&mut u8_bytes) {
            println!("Failed to read from TcpStream: {e}");
            return None;
        }
        let u8_num = u8::from_be_bytes(u8_bytes);

        Some(u8_num)
    }
}

impl ReadInt for TcpStream {}

struct Handshake {
    info_hash: Vec<u8>,
    peer_id: Vec<u8>,
}

impl Handshake {
    fn new(info_hash: &Vec<u8>) -> Self {
        Self {
            info_hash: info_hash.clone(),
            peer_id: "01234567890123456789".as_bytes().to_vec(),
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut handshake = Vec::<u8>::new();

        let len:[u8;1] = [19_u8];
        let _ = handshake.write(&len);

        let protocol = "BitTorrent protocol";
        let _ = handshake.write(protocol.as_bytes());

        let reserved:[u8;8] = [0;8];
        let _ = handshake.write(&reserved);

        let _ = handshake.write(&self.info_hash);

        let _ = handshake.write(&self.peer_id);

        assert!(68 == handshake.len());
        handshake
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let mut handshake:[u8;68] = [0;68];
        if let Err(read_err) = stream.read_exact(&mut handshake) {
            println!("Failed to read peer handshake message: {read_err}");
            return None;
        }

        let mut start = 0;
        let mut end = 0;

        end += 1;
        let Some(len_slice) = handshake.get(start..end) else {
            return None;
        };
        if len_slice.is_empty() {
            return None;
        }
        let len = len_slice[0];
        if len != 19 {
            return None;
        }

        start = end;
        end += 19;
        let Some(proto_name) = handshake.get(start..end) else {
            println!("Failed to get protocol name in handshake");
            return None;
        };
        let proto_str = match str::from_utf8(proto_name){
            Ok(p) => p,
            Err(e) => {
                println!("Protocol name is not utf8: {e}");
                return None;
            }
        };
        if proto_str != "BitTorrent protocol" {
            println!("Protocol name in handshake is wrong");
            return None;
        }
        //println!("Protocol name: {proto_str}");

        /* reserved bytes */
        end += 8;

        start = end;
        end += 20;
        let Some(info_hash_bytes) = handshake.get(start..end) else {
            println!("Failed to get info hash in handshake");
            return None;
        };

        start = end;
        end += 20;
        let Some(peer_id_bytes) = handshake.get(start..end) else {
            println!("Failed to get peer-id in handshake");
            return None;
        };


        Some(Self {
            info_hash: info_hash_bytes.to_vec(),
            peer_id: peer_id_bytes.to_vec(),
        })
    }
}

struct Bitfields {
    header: MsgHeader,
    bitfields: Vec<u8>,
}

impl Bitfields {
    fn to_bytes(&self) -> Vec<u8> {
        self.header.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Bitfields> {
        let Some(header) = MsgHeader::from_stream(stream) else {
            return None;
        };

        if 5 != header.msg_type {
            println!("Got a message of type {} while waiting for a bitfield message", 
                header.msg_type);
            return None;
        }

        let payload_length = header.length - 1;
        let mut bitfields = Vec::<u8>::new();
        for _ in 0..payload_length {
            let mut msg = [0_u8; 1];
            if let Err(e) = stream.read_exact(&mut msg) {
                println!("Failed to read payload for bitfield message: {e}");
                return None;
            }
            bitfields.push(msg[0]);
        }

        Some(Self {
            header,
            bitfields,
        })
    }

    fn count(&self) -> u32 {
        self.bitfields
            .iter()
            .map(|b| b.count_ones())
            .sum()
    }
}

struct Interested {
    header: MsgHeader,
}

impl Interested {
    fn new() -> Self {
        let header = MsgHeader::new(1, 2);
        Self {header}
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.header.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let Some(header) = MsgHeader::from_stream(stream) else {
            return None;
        };

        if header.msg_type != 2 {
            return None;
        }

        Some(Self {header})
    }
}

struct Unchoke {
    header: MsgHeader,
}

impl Unchoke {
    fn new() -> Self {
        let header = MsgHeader::new(1, 1);
        Self {header}
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.header.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let Some(header) = MsgHeader::from_stream(stream) else {
            return None;
        };

        if header.msg_type != 1 {
            return None;
        }

        Some(Self {header})
    }
}

struct MsgHeader {
    length: u32,
    msg_type: u8,
}

impl MsgHeader {
    fn new(length: u32, msg_type: u8) -> Self {
        Self {
            length,
            msg_type,
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut header = Vec::<u8>::new();

        let _ = header.write(&self.length.to_be_bytes());
        let _ = header.write(&self.msg_type.to_be_bytes());

        header
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let Some(length) = stream.read_u32() else {
            println!("Failed to read msg length for msg header");
            return None;
        };

        let Some(msg_type) = stream.read_u8() else {
            println!("Failed to read msg type for msg header");
            return None;
        };
        //println!("MsgHeader::from_stream(): length={length}, msg_type={msg_type}");

        Some(Self {
            length,
            msg_type
        })

    }
}

struct Request {
    header: MsgHeader,
    index: u32,
    begin: u32,
    length: u32,
}

impl Request {
    fn new(index: u32, begin: u32, length: u32) -> Self {
        let header = MsgHeader::new(13, 6);
        Self {
            header,
            index,
            begin,
            length,
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut request = Vec::<u8>::new();
        let _ = request.write(&self.header.to_bytes());
        let _ = request.write(&self.index.to_be_bytes());
        let _ = request.write(&self.begin.to_be_bytes());
        let _ = request.write(&self.length.to_be_bytes());

        request
    }

    fn from_stream(_stream: &mut TcpStream) -> Option<Self> {
        todo!();
    }

}

struct Piece {
    header: MsgHeader,
    index: u32,
    begin: u32,
    block: Vec<u8>,
}

impl Piece {
    fn to_bytes(&self) -> Vec<u8> {
        todo!();
    }


    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let Some(header) = MsgHeader::from_stream(stream) else {
            return None;
        };

        if header.msg_type != 7 {
            println!("Wrong msg_type:{}, looking for 7", header.msg_type);
            return None;
        }

        let Some(index) = stream.read_u32() else {
            println!("Couldn't read index");
            return None;
        };

        let Some(begin) = stream.read_u32() else {
            println!("Couldn't read index");
            return None;
        };

        let piece_length:usize = (header.length - 1 - 4 - 4) as usize;
        if piece_length > 16*1024 /* 16KiB */ {
            println!("Piece length({piece_length}) is greater than 16KB");
            return None;
        }

        let mut piece_buf = [0_u8;16384];
        let Some(piece_slice) = piece_buf.get_mut(0..piece_length) else {
            return None;
        };

        
        if let Err(e) = stream.read_exact(piece_slice) {
            println!("Failed to read piece data: {e}");
            return None;
        }

        //println!("length: {}, index: {index}, begin: {begin}", header.length);

        Some(Piece {
            header,
            index,
            begin,
            block: piece_slice.to_vec(),
        })

        /*
        let mut handshake = [0;12];
        if let Err(read_err) = stream.read_exact(&mut handshake) {
            println!("Failed to read peer handshake message: {read_err}");
            return None;
        }

        let mut start = 0;
        let mut end = 0;

        end += 1;
        let Some(len_slice) = handshake.get(start..end) else {
            return None;
        };
        if len_slice.is_empty() {
            return None;
        }
        let len = len_slice[0];
        if len != 19 {
            return None;
        }

        start = end;
        end += 19;
        let Some(proto_name) = handshake.get(start..end) else {
            println!("Failed to get protocol name in handshake");
            return None;
        };
        let proto_str = match str::from_utf8(proto_name){
            Ok(p) => p,
            Err(e) => {
                println!("Protocol name is not utf8: {e}");
                return None;
            }
        };
        if proto_str != "BitTorrent protocol" {
            println!("Protocol name in handshake is wrong");
            return None;
        }
        */
        //println!("Protocol name: {proto_str}");

        /* reserved bytes */
        /*
        end += 8;

        start = end;
        end += 20;
        let Some(info_hash_bytes) = handshake.get(start..end) else {
            println!("Failed to get info hash in handshake");
            return None;
        };

        start = end;
        end += 20;
        let Some(peer_id_bytes) = handshake.get(start..end) else {
            println!("Failed to get peer-id in handshake");
            return None;
        };


        Some(Self {
            info_hash: info_hash_bytes.to_vec(),
            peer_id: peer_id_bytes.to_vec(),
        })


        None
        */
    }
}


struct TorrentClient {
    torrent: Torrent,
}

impl TorrentClient {
    fn print_info(&self) {
        self.torrent.print();
    }

    fn fetch_peers(&self) -> Option<Vec<(Ipv4Addr, u16)>> {
        let Some(url) = self.prepare_tracker_url() else {
            return None;
        };
        //println!("Url: {}", url);

        let Some(body) = self.fetch_response_body(url) else {
            return None;
        };

        let (_remaining, body_bvalue) = BValue::decode_value(&body);
        //body_bvalue.print();

        let Some(peer_details) = self.extract_peer_details(body_bvalue) else {
            return None;
        };

        peer_details.iter().for_each(|(ip, port)| println!("{ip}:{port}"));

        Some(peer_details)
    }

    fn exchange_handshake(&self, peer_ip_port: &str) -> Option<(TcpStream, Handshake)>  {
        //self.print_info();
        //self.handle_peers();

        let Some((peer_ip_addr, peer_port)) = self.parse_ip_port(peer_ip_port) else {
            return None;
        };
        //println!("peer IP:port: {peer_ip_addr}:{peer_port}");

        let handshake = Handshake::new(&self.torrent.info_hash);

        let Some(mut stream) = self.peer_connect(peer_ip_addr, peer_port) else {
            return None;
        };

        if let Err(write_err) = stream.write_all(&handshake.to_bytes()) {
            println!("Failed to write handshake message to peer: {write_err}");
            return None;
        }

        let Some(peer_handshake) = Handshake::from_stream(&mut stream) else {
            return None;
        };

        println!("Peer ID: {}", hex::encode(&peer_handshake.peer_id));

        Some((stream, peer_handshake))
    }

    fn handle_download_piece(&self, output_filename: &str, piece_index: u32) {
        let Some(piece) = self.handle_download_piece_02(piece_index) else {
            println!("Failed to get the piece for index {piece_index}");
            return;
        };

        let append = false;
        if self.write_piece(&piece, output_filename, append).is_none() {
            println!("Failed to write piece to output file");
            return;
        }
    }

    fn handle_download(&self, output_filename: &str) -> Option<()> {
        let Some(mut stream) = self.prepare_for_download() else {
            return None;
        };

        let n_pieces = self.torrent.pieces.len();
        for piece_index in 0..n_pieces {
            let Some(piece) = self.get_piece(&mut stream, piece_index as u32) else {
            //let Some(piece) = self.handle_download_piece_02(i as u32) else {
                println!("Failed to download piece-{}", piece_index);
                return None;
            };
            println!("Downloaded piece-{piece_index}, len: {}", piece.len());
            self.write_piece(&piece, output_filename, true);
        }

        Some(())
    }

    fn prepare_for_download(&self) -> Option<TcpStream> {
        let Some(peers) =  self.fetch_peers() else {
            println!("Failed to fetch peers");
            return None;
        };

        let Some(peer) =  peers.first() else {
            println!("Peers list is empty");
            return None;
        };

        let peer_ip_port = format!("{}:{}", peer.0, peer.1);

        let Some((mut stream, _peer_handshake)) = self.exchange_handshake(&peer_ip_port) else {
            println!("Failed to exchange handshake message with peer");
            return None;
        };
        println!("Exchanged handshakes");
        
        let Some(bitfield) = Bitfields::from_stream(&mut stream) else {
            println!("Failed to read bitfield message");
            return None;
        };

        if bitfield.count() != (self.torrent.pieces.len() as u32) {
            println!("All pieces aren't availabe with the peer. Returning.");
            return None;
        }

        if self.write_interested_msg(&mut stream) == None {
            println!("Failed to write interested message");
            return None;
        }

        if self.read_unchoke_msg(&mut stream).is_none() {
            println!("Failed to read unchoke message");
            return None;
        }

        Some(stream)
    }

    fn handle_download_piece_02(&self, piece_index: u32) -> Option<Vec<u8>> {
        let Some(mut stream) = self.prepare_for_download() else {
            return None;
        };

        self.get_piece(&mut stream, piece_index)
    }

    fn write_piece(&self, piece: &Vec<u8>, output_filename: &str, append: bool) -> Option<()> {
        /* TODO: create file separately. Don't open file for each append. Use same handle.
         * Handle case where file may already exist.
         */
        //println!("Output_filename: {output_filename}");
        let Some(parent_dir) = Path::new(output_filename).parent() else {
            println!("Failed to get parent directory of {output_filename}");
            return None;
        };
        //println!("parent_dir: {parent_dir:?}");

        if parent_dir != "" {
            if let Err(e) = DirBuilder::new()
                                .recursive(true)
                                .create(parent_dir) {
                println!("Failed to create directory: {parent_dir:?}: {e}");
                return None;
            }
            //println!("Created directory: {parent_dir:?}");
        }
        //println!("Directory: {parent_dir:?} exists");

        let mut f = match OpenOptions::new()
                                .create(true)
                                .write(true)
                                .append(append)
                                .open(output_filename) {
            Ok(f) => f,
            Err(e) => {
                println!("Failed to open file: {output_filename} for writing: {e}");
                return None;
            }
        };

        if let Err(e) = f.write_all(&piece) {
            println!("Failed to write received piece to file: {e}");
            return None;
        }

        Some(())
    }

    fn read_unchoke_msg(&self, stream: &mut TcpStream) -> Option<Unchoke> {
        let Some(unchoke) = Unchoke::from_stream(stream) else {
            return None;
        };

        Some(unchoke)
    }

    fn write_req_msg(&self, stream: &mut TcpStream, index: u32, begin: u32, length: u32) -> Option<()> {
        let request = Request::new(index, begin, length);

        if let Err(e) = stream.write_all(&request.to_bytes()) {
            println!("Failed to write request message: {e}");
            return None;
        }
        //print!("Wrote req msg, ");

        Some(())
    }

    fn read_piece_msg(&self, stream: &mut TcpStream) -> Option<Piece> {
        Piece::from_stream(stream)
    }

    fn build_begin_length_pairs(&self, piece_length: u32) -> Vec<(u32, u32)> {
        //println!("Piece length: {piece_length}, {}", self.torrent.piece_length);

        let mut begin_length_pairs = Vec::new();

        let mut start = 0_u32;
        let block_size:u32 = 16*1024;
        let mut end = block_size;

        while end  <= piece_length {
            begin_length_pairs.push((start, block_size));
            start = end;
            end += block_size;
        }
        if end > piece_length {
            end = end - block_size;
        }
        //println!("End: {end}, piece_length: {piece_length}");

        if end < piece_length {
            let remaining = piece_length - end;
            start = end;
            //println!("Here");
            //println!("start={start}, len={remaining}");
            begin_length_pairs.push((start, remaining));
        }

        begin_length_pairs
    }

    fn get_piece(&self, stream: &mut TcpStream, piece_index: u32) -> Option<Vec<u8>> {

        let mut piece_length = self.torrent.piece_length;
        if piece_index == (self.torrent.pieces.len() - 1) as u32 {
            let calculated = (self.torrent.pieces.len() as i64) * self.torrent.piece_length ;
            let extra = calculated - self.torrent.length;
            piece_length -= extra;
            println!("Last piece. length adjusted.")
        }

        let begin_length_pairs = self.build_begin_length_pairs(piece_length as u32);

        //println!("n-blocks: {}", begin_length_pairs.len());
        //println!("{begin_length_pairs:?}");

        let mut piece = Vec::<u8>::new();
        for (_i, (begin, length)) in begin_length_pairs.iter().enumerate() {
            self.write_req_msg(stream, piece_index as u32, *begin, *length);

            //print!("{i}. Waiting for piece msg: begin={begin}, length={length}, ");
            let Some(mut piece_msg) = self.read_piece_msg(stream) else {
                println!("Failed to read a Piece message");
                return None;
            };
            //println!("read piece");
            piece.append(&mut piece_msg.block);
        }

        let mut sha1_obj = Sha1::default();
        sha1_obj.digest(&piece[..]);

        let received_hash =  hex::encode(&sha1_obj.to_bytes());
        let Some(expected_hash_vec) = self.torrent.pieces.get(piece_index as usize) else {
            println!("Piece-index out of range.");
            return None;
        };
        let expected_hash = hex::encode(expected_hash_vec);

        if received_hash != expected_hash {
            println!("Mismatch: Expected hash: {expected_hash}, received_hash: {received_hash}");
            return None;
        }

        //println!("Received piece of length: {}, hashes match", piece.len());

        Some(piece)

    }

    fn read_msg_hdr(&self, stream: &mut TcpStream) -> Option<(u32, u8)> {
        let mut msg_length_bytes = [0_u8;4];
        if let Err(e) = stream.read_exact(&mut msg_length_bytes) {
            println!("Failed to read msg length for msg header: {e}, {:?}", msg_length_bytes);
            let mut buf = Vec::<u8>::new();
            let sz_res = stream.read(&mut buf);
            println!("sz_res: {sz_res:?}, buf: {buf:?}");
            return None;
        }
        println!("read_msg_hdr(): Msg-length: {:?}", msg_length_bytes);
        let msg_length = u32::from_be_bytes(msg_length_bytes);

        let mut msg_type = [0_u8;1];
        if let Err(e) = stream.read_exact(&mut msg_type) {
            println!("Failed to read msg type for bitfield message: {e}");
            return None;
        }
        let msg_type = u8::from_be_bytes(msg_type);

        Some((msg_length, msg_type))
    }

    fn write_interested_msg(&self, stream: &mut TcpStream) -> Option<()> {
        let interested = Interested::new();
        if let Err(e) = stream.write_all(&interested.to_bytes()) {
            println!("Failed to write interested message: {e}");
            return None;
        }

        Some(())
    }

    fn peer_connect(&self, peer_ip_addr: Ipv4Addr, peer_port: u16) -> Option<TcpStream> {
        let mut s_addr_iter = match (peer_ip_addr, peer_port).to_socket_addrs() {
            Ok(s_addr) => s_addr,
            Err(e) => {
                println!("Failed to create a socket_addr from {peer_ip_addr}:{peer_port}:{e}");
                return None;
            }
        };

        let Some(sock_addr) = s_addr_iter.next() else {
            println!("Socket address iterator is empty");
            return None;
        };

        let stream = match TcpStream::connect(sock_addr) {
            Ok(stream) => stream,
            Err(e) =>{
                println!("Failed to connect to {peer_ip_addr}:{peer_port}: {e}");
                return None;
            }
        };

        Some(stream)
    }

    fn parse_ip_port(&self, peer_ip_port: &str) -> Option<(Ipv4Addr, u16)> {
        let Some(port_idx) = peer_ip_port.find(":") else {
            println!("Failed to extract IP-port details from {peer_ip_port}. Returning.");
            return None;
        };

        let Some(ip_str) = peer_ip_port.get(0..port_idx) else {
            println!("Failed to extract IP from {peer_ip_port}. Returning.");
            return None;
        };
        let peer_ip_addr = match ip_str.parse::<Ipv4Addr>() {
            Ok(ip) => ip,
            Err(e) => {
                println!("Failed to parse IP address: {ip_str}: {e}. Returning.");
                return None;
            }
        };

        let Some(port_str) = peer_ip_port.get(port_idx+1..) else {
            println!("Failed to extract port details. Returning.");
            return None;
        };

        let peer_port = match port_str.parse::<u16>() {
            Ok(p) => p,
            Err(e) => {
                println!("Failed to parse port from {port_str}: {e}");
                return None;
            }
        };

        Some((peer_ip_addr, peer_port))

    }

    fn parse_ip_port_bytes<'a>(&self, peer_ip_port_bytes: &'a [u8]) -> Option<(&'a [u8], Ipv4Addr, u16)> {
        let mut remaining = peer_ip_port_bytes;

        let Some(peer_ip_bytes) = remaining.get(0..4) else {
            return None;
        };
        let Some(rem) = remaining.get(4..) else {
            return None;
        };
        remaining = rem;

        let mut peer_ip_array:[u8;4] = [0, 0, 0, 0];
        for i in 0..4 {
            peer_ip_array[i] = *peer_ip_bytes.get(i).unwrap();
        }
        let peer_ip_addr = Ipv4Addr::from_octets(peer_ip_array);

        let Some(peer_port_bytes) = remaining.get(0..2) else {
            return None;
        };
        let Some(rem) = remaining.get(2..) else {
            return None;
        };
        remaining = rem;

        let mut peer_port_array:[u8;2] = [0, 0];
        for i in 0..2 {
            peer_port_array[i] = *peer_port_bytes.get(i).unwrap();
        }
        let port_number = u16::from_be_bytes(peer_port_array);

        Some((remaining, peer_ip_addr, port_number))
    }

    fn prepare_tracker_url(&self) -> Option<Url> {
        let hash_string = percent_encoding::percent_encode
            (&self.torrent.info_hash, percent_encoding::NON_ALPHANUMERIC)
            .to_string();

        let tracker_url = format!("{}?info_hash={hash_string}",
                                        self.torrent.tracker_url);

        let mut url = match Url::parse(&tracker_url) {
            Ok(url) => url,
            Err(e) => {
                println!("Failed to parse url: {tracker_url}: {e}");
                return None;
            }
        };

        //self.torrent.print();

        url.query_pairs_mut()
            .append_pair("peer_id", "12345678901234567890")
            .append_pair("port", "6881")
            .append_pair("uploaded", "0")
            .append_pair("downloaded", "0")
            .append_pair("left", &self.torrent.length.to_string())
            .append_pair("compact", "1"); /* https://www.bittorrent.org/beps/bep_0023.html */

        Some(url)
    }

    fn fetch_response_body(&self, url: Url) -> Option<Bytes> {
        let response = match reqwest::blocking::get(url) {
            Ok(response) => response,
            Err(e) => {
                println!("Failed to GET url: {e}");
                return None;
            }
        };
        //println!("Response: {:?}", response);

        let body = match response.bytes() {
            Ok(b) => b,
            Err(e) => {
                println!("Failed to get response body: {e}");
                return None;
            }
        };

        Some(body)
    }

    fn extract_peer_details(&self, body_bvalue: BValue) -> Option<Vec<(Ipv4Addr, u16)>> {
        /* Compact form: https://www.bittorrent.org/beps/bep_0023.html */
        let BDict((body_dict, _done)) = body_bvalue else {
            println!("Body is not a bencoded dictionary. Returning.");
            return None;
        };

        let mut peer_details = Vec::<(Ipv4Addr, u16)>::new();
        
        for (k, v) in body_dict {
            if k != "peers" {
                continue;
            }

            let BBytes(peers) = &v else {
                continue;
            };

            let mut remaining:&[u8] = peers;
            while !remaining.is_empty() {

                let Some((rem, peer_ip_addr, peer_port)) 
                    = self.parse_ip_port_bytes(remaining) else {
                    break;
                };
                remaining = rem;

                peer_details.push((peer_ip_addr, peer_port));

            }
        }

        Some(peer_details)
    }

}

#[derive(Parser)]
#[command(name = "MyTorrentClient")]
#[command(version = "0.1")]
#[command(about = "--------------------------------\n\
                   An impl of BitTorrent client    \n\
                   --------------------------------", long_about = None)]
#[command(arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    ///Decode bencoded strings, integers, lists and dictionaries
    Decode(DecodeArgs),

    ///Print info about a torrent file
    Info(InfoArgs),

    ///Print out a list of peers 
    Peers(PeersArgs),

    ///Print PeerID fetched during a handshake
    Handshake(HandshakeArgs),

    ///Download one piece of the file
    #[command(name="download_piece")]
    DownloadPiece(DownloadPieceArgs),

    ///Download the whole file
    Download(DownloadArgs),
}

#[derive(Args, Debug)]
struct DecodeArgs {
   ///Value to decode
   value: String, 
}

#[derive(Args, Debug)]
struct InfoArgs {
    ///Torrent file
    file_name: String,
}


#[derive(Args, Debug)]
struct PeersArgs {
    ///Torrent file
    file_name: String,
}

#[derive(Args, Debug)]
struct HandshakeArgs {
    ///Torrent file
    file_name: String,

    ///Peer IP:port
    peer_ip_port: String,
}

#[derive(Args, Debug)]
struct DownloadPieceArgs {
    #[arg(short = 'o', long)]
    ///Output filename
    output_filename: String,

    ///Torrent file
    file_name: String,

    ///Piece index
    piece_index: u32,
}

#[derive(Args, Debug)]
struct DownloadArgs {
    #[arg(short = 'o', long)]
    ///Output filename
    output_filename: String,

    ///Torrent file
    file_name: String,
}


fn main() {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            match e.kind() {
                DisplayHelp => {
                    print!("{e}");
                },
                _ => {
                    println!("Failed to parse arguments: {e}");
                }
            }
            return;
        },
    };

    match cli.command {
        Commands::Decode(args) => handle_decode(&args.value),
        Commands::Info(info_args) => {
            let Some(torrent) = Torrent::new(&info_args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient {torrent};

            torrent_client.print_info();
        },
        Commands::Peers(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient {torrent};

            torrent_client.fetch_peers();
        },
        Commands::Handshake(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient {torrent};

            torrent_client.exchange_handshake(&args.peer_ip_port);

        },
        Commands::DownloadPiece(args) => {

            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient {torrent};

            torrent_client.handle_download_piece(&args.output_filename, args.piece_index);

        },
        Commands::Download(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient {torrent};

            torrent_client.handle_download(&args.output_filename);

        }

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

