use crate::BValue;
use crate::BValue::{BBytes, BDict, BInt};
use crate::BValueMethods;

use sha::sha1::Sha1;
use sha::utils::{Digest, DigestExt};

use std::fs::OpenOptions;

use std::io::prelude::*;

use url::Url;

use std::borrow::Cow;

pub struct Torrent {
    pub tracker_url: String,
    pub piece_length: i64,
    pub length: i64,
    pub info_hash: Vec<u8>,
    pub pieces: Vec<Vec<u8>>,
    full_file: Vec<u8>,
    decoded: BValue,
}

impl Torrent {
    pub fn new(torrent_file: &str) -> Option<Torrent> {
        let full_file = Self::read_torrent_file(torrent_file)?;

        let (_rem, value) = BValue::decode_value(&full_file);
        //value.print();

        let BDict((torrent_dict, _done)) = &value else {
            println!("Torrent file isn't a dictionary. Exiting.");
            return None;
        };

        let mut tracker_url = String::new();
        let mut piece_length = 0_i64;
        let mut length = 0_i64;
        let mut pieces = Vec::<Vec<u8>>::new();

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
                        Torrent::add_pieces(&mut pieces, value_02);
                        /*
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
                        */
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

    pub fn from_uri(magnet_uri: &str) -> Option<Torrent> {
        let url = match Url::parse(magnet_uri) {
            Ok(url) => url,
            Err(e) => {
                println!("Failed to parse url: {magnet_uri}: {e}");
                return None;
            }
        };

        let mut tracker = Cow::from("");
        let mut info_hash_str = Cow::from("");
        for (k, v) in url.query_pairs() {
            if k == "tr" {
                tracker = v.to_owned();
            } else if k == "xt" {
                info_hash_str = match v.strip_prefix("urn:btih:") {
                    Some(s) => Cow::from(s.to_string()),
                    None => Cow::from(""),
                };
            }
        }

        if tracker.is_empty() || info_hash_str.is_empty() {
            return None;
        }

        let info_hash = match hex::decode(&*info_hash_str) {
            Ok(h) => h,
            Err(e) => {
                println!("Failed to decode hash value in URI: {e}");
                return None;
            }
        };

        Some(Self {
            tracker_url: tracker.to_string(),
            piece_length: 0,
            length: 10_000,
            info_hash,
            pieces: Vec::new(),
            full_file: Vec::new(),
            decoded: BValue::BNoValue,
        })
    }

    pub fn read_torrent_file(torrent_file: &str) -> Option<Vec<u8>> {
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

        Some(buf)
    }

    pub fn print(&self) {
        println!("Tracker URL: {}", self.tracker_url);
        println!("Length: {}", self.length);
        println!("Piece Length: {}", self.piece_length);
        println!("Info Hash: {}", hex::encode(&self.info_hash));
        self.print_piece_hashes();
    }

    pub fn add_pieces(pieces: &mut Vec<Vec<u8>>, value: &BValue) {
        let BBytes(v) = value else {
            return;
        };

        if v.len() % 20 != 0 {
            println!("pieces value length is not a multiple of 20. Dropping it.");
            return;
        }

        let mut start = 0;
        let mut end = 20;
        while let Some(next_piece) = v.get(start..end) {
            pieces.push(next_piece.to_vec());
            start = end;
            end += 20;
        }
    }

    fn print_piece_hashes(&self) {
        println!("Piece Hashes:");
        for piece in self.pieces.iter() {
            println!("{}", hex::encode(piece));
        }
    }
}
