use crate::Torrent;
use std::net::Ipv4Addr;
use std::net::TcpStream;
use std::net::ToSocketAddrs;

use std::fs::{DirBuilder, OpenOptions};

use std::path::Path;

use sha::sha1::Sha1;
use sha::utils::{Digest, DigestExt};

use url::Url;

use bytes::Bytes;

use crate::BValue;
use crate::BValue::{BBytes, BDict, BInt};
use crate::BValueMethods;

use std::io::prelude::*;

trait ReadInt: std::io::Read {
    fn read_u32(&mut self) -> Option<u32> {
        let mut u32_bytes = [0_u8; 4];
        if let Err(e) = self.read_exact(&mut u32_bytes) {
            println!("Failed to read from TcpStream: {e}");
            return None;
        }
        let u32_num = u32::from_be_bytes(u32_bytes);

        Some(u32_num)
    }

    fn read_u16(&mut self) -> Option<u16> {
        let mut u16_bytes = [0_u8; 2];
        if let Err(e) = self.read_exact(&mut u16_bytes) {
            println!("Failed to read from TcpStream: {e}");
            return None;
        }
        let u16_num = u16::from_be_bytes(u16_bytes);

        Some(u16_num)
    }

    fn read_u8(&mut self) -> Option<u8> {
        let mut u8_bytes = [0_u8; 1];
        if let Err(e) = self.read_exact(&mut u8_bytes) {
            println!("Failed to read from TcpStream: {e}");
            return None;
        }
        let u8_num = u8::from_be_bytes(u8_bytes);

        Some(u8_num)
    }
}

impl ReadInt for TcpStream {}

pub struct Handshake {
    pub info_hash: Vec<u8>,
    pub peer_id: Vec<u8>,
    pub extensions: bool,
}

impl Handshake {
    fn new(info_hash: &[u8], extensions: bool) -> Self {
        Self {
            info_hash: info_hash.to_vec(),
            peer_id: "01234567890123456789".as_bytes().to_vec(),
            extensions,
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut handshake = Vec::<u8>::new();

        let len: [u8; 1] = [19_u8];
        let _ = handshake.write(&len);

        let protocol = "BitTorrent protocol";
        let _ = handshake.write(protocol.as_bytes());

        let mut reserved: [u8; 8] = [0; 8];
        if self.extensions {
            reserved[5] = 16;
        }
        let _ = handshake.write(&reserved);

        let _ = handshake.write(&self.info_hash);

        let _ = handshake.write(&self.peer_id);

        assert!(68 == handshake.len());
        handshake
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let mut handshake: [u8; 68] = [0; 68];
        if let Err(read_err) = stream.read_exact(&mut handshake) {
            println!("Failed to read peer handshake message: {read_err}");
            return None;
        }

        let mut start = 0;
        let mut end = 0;

        end += 1;

        let len_slice = handshake.get(start..end)?;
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
        let proto_str = match str::from_utf8(proto_name) {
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
        start = end;
        end += 8;
        let Some(reserved) = handshake.get(start..end) else {
            println!("Failed to get reserved bytes in handshake");
            return None;
        };

        let Some(extensions_byte) = reserved.get(5) else {
            println!(
                "Failed to get extensions from the reserved bytes: reserved-len={}.",
                reserved.len()
            );
            return None;
        };
        let mut extensions = false;
        if *extensions_byte == 16 {
            extensions = true;
        }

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
            extensions,
        })
    }
}

pub struct Bitfields {
    header: MsgHeader,
    bitfields: Vec<u8>,
}

impl Bitfields {
    fn to_bytes(&self) -> Vec<u8> {
        self.header.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Bitfields> {
        let header = MsgHeader::from_stream(stream)?;

        if 5 != header.msg_type {
            println!(
                "Got a message of type {} while waiting for a bitfield message",
                header.msg_type
            );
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

        Some(Self { header, bitfields })
    }

    fn count(&self) -> u32 {
        self.bitfields.iter().map(|b| b.count_ones()).sum()
    }
}

struct Interested {
    header: MsgHeader,
}

impl Interested {
    fn new() -> Self {
        let header = MsgHeader::new(1, 2);
        Self { header }
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.header.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let header = MsgHeader::from_stream(stream)?;

        if header.msg_type != 2 {
            return None;
        }

        Some(Self { header })
    }
}

struct Unchoke {
    header: MsgHeader,
}

impl Unchoke {
    fn new() -> Self {
        let header = MsgHeader::new(1, 1);
        Self { header }
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.header.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<Self> {
        let header = MsgHeader::from_stream(stream)?;

        if header.msg_type != 1 {
            return None;
        }

        Some(Self { header })
    }
}

struct MsgHeader {
    length: u32,
    msg_type: u8,
}

impl MsgHeader {
    fn new(length: u32, msg_type: u8) -> Self {
        Self { length, msg_type }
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

        Some(Self { length, msg_type })
    }

    fn print(&self) {
        println!("Header: len:{}, type:{}", self.length, self.msg_type);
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
        let header = MsgHeader::from_stream(stream)?;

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

        let piece_length: usize = (header.length - 1 - 4 - 4) as usize;
        if piece_length > 16 * 1024
        /* 16KiB */
        {
            println!("Piece length({piece_length}) is greater than 16KB");
            return None;
        }

        let mut piece_buf = [0_u8; 16384];
        let piece_slice = piece_buf.get_mut(0..piece_length)?;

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
    }
}

pub struct ExtMsg {
    header: MsgHeader,
    ext_msg_id: u8,
    payload: BValue,
}

impl ExtMsg {
    pub fn new(payload: &str, id: u8) -> Self {
        let hshake_str = payload;
        let (remaining, payload) = BValue::decode_dict(hshake_str.as_bytes());
        assert!(remaining.is_empty());
        assert!(payload.is_dict());

        let header = MsgHeader::new(1 + 1 + hshake_str.len() as u32, 20);
        Self {
            header,
            ext_msg_id: id,
            payload,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut extension = Vec::<u8>::new();
        let _ = extension.write(&self.header.to_bytes());
        let _ = extension.write(&self.ext_msg_id.to_be_bytes());
        BValue::encode_value(&self.payload, &mut extension);

        extension
    }

    pub fn from_stream(stream: &mut TcpStream) -> Option<(Vec<u8>, ExtMsg)> {
        let Some(header) = MsgHeader::from_stream(stream) else {
            println!("Failed to read msg header for Extension");
            return None;
        };
        //header.print();

        let Some(extension_msg_id) = stream.read_u8() else {
            println!("Failed to read Extension Msg ID for Extension");
            return None;
        };
        //println!("Ext msg id: {extension_msg_id}");

        let mut buf = vec![0_u8; (header.length - 2) as usize];

        //let mut buf = [0;40];
        if let Err(e) = stream.read_exact(&mut buf) {
            println!("Failed to read payload for Extension message: {e}");
            return None;
        }

        let (remaining, payload) = BValue::decode_value(&buf);
        //println!("Remaining bytes: {}, buf bytes: {}", remaining.len(), buf.len());
        //supported.print();

        //println!("Extension payload: {buf:?}");

        //println!("Header len: {}, type: {}", header.length, header.msg_type);

        let remaining = remaining.to_vec();
        Some((
            remaining,
            ExtMsg {
                header,
                ext_msg_id: extension_msg_id,
                payload,
            },
        ))
    }
}

pub struct ExtHandshake {
    ext_msg: ExtMsg,
    /*
    header: MsgHeader,
    ext_msg_id: u8,
    supported: BValue,
    */
}

impl ExtHandshake {
    pub fn new() -> Self {
        let ext_msg = ExtMsg::new("d1:md11:ut_metadatai99eee", 0_u8);

        Self { ext_msg }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.ext_msg.to_bytes()
    }

    pub fn from_stream(stream: &mut TcpStream) -> Option<ExtHandshake> {
        let (_remaining, ext_msg) = ExtMsg::from_stream(stream)?;

        Some(Self { ext_msg })
    }

    fn metadata_id(&self) -> Option<u8> {
        //println!("metadata_id():");
        //self.ext_msg.payload.print();
        let m_dict = self.ext_msg.payload.get_dict("m")?;
        match m_dict {
            BDict((kv, _completed)) => {
                for (k, v) in kv {
                    if k != "ut_metadata" {
                        continue;
                    }

                    let BInt(id) = v else {
                        println!("ut_metadata is not an integer. Discarding it.");
                        return None;
                    };

                    if !(0..=255).contains(&id) {
                        println!("ut_metadata is not between 0 & 255. Discarding it.");
                        return None;
                    }

                    return Some(id as u8);
                    //println!("Peer Metadata Extension ID: {id}");
                }
            }
            _ => {
                return None;
            }
        }

        None
    }
}

pub struct ExtRequest {
    ext_msg: ExtMsg,
}

impl ExtRequest {
    fn new(ext_msg_id: u8) -> Self {
        let ext_msg = ExtMsg::new("d8:msg_typei0e5:piecei0ee", ext_msg_id);
        Self { ext_msg }
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.ext_msg.to_bytes()
    }

    fn from_stream(stream: &mut TcpStream) -> Option<ExtRequest> {
        let (_remaining, ext_msg) = ExtMsg::from_stream(stream)?;

        Some(Self { ext_msg })
    }
}

pub struct ExtData {
    ext_msg: ExtMsg,
    metadata_contents: BValue,
}

impl ExtData {
    fn to_bytes(&self) -> Vec<u8> {
        todo!();
    }

    fn from_stream(stream: &mut TcpStream) -> Option<ExtData> {
        let (remaining, ext_msg) = ExtMsg::from_stream(stream)?;

        let (_remaining, metadata_contents) = BValue::decode_value(&remaining);

        //metadata_contents.print();

        //println!("remaining: {remaining:?}");

        Some(Self {
            ext_msg,
            metadata_contents,
        })
    }

    fn print(&self) {
        println!("Header:");
        self.ext_msg.header.print();
        println!("Payload:");
        self.ext_msg.payload.print();
        println!("Metadata:");
        self.metadata_contents.print();
    }
}

pub struct TorrentClient {
    pub torrent: Torrent,
}

impl TorrentClient {
    /* Part-01 */
    pub fn print_info(&self) {
        self.torrent.print();
    }

    pub fn fetch_peers(&self) -> Option<Vec<(Ipv4Addr, u16)>> {
        let url = self.prepare_tracker_url()?;
        //println!("Url: {}", url);

        let body = self.fetch_response_body(url)?;

        let (_remaining, body_bvalue) = BValue::decode_value(&body);
        //body_bvalue.print();

        let peer_details = self.extract_peer_details(body_bvalue)?;

        peer_details
            .iter()
            .for_each(|(ip, port)| println!("{ip}:{port}"));

        Some(peer_details)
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

    pub fn exchange_handshake(&self, peer_ip_port: &str, extensions: bool,) -> Option<(TcpStream, Handshake)> {
        //self.print_info();
        //self.handle_peers();

        let (peer_ip_addr, peer_port) = self.parse_ip_port(peer_ip_port)?;
        //println!("peer IP:port: {peer_ip_addr}:{peer_port}");

        let handshake = Handshake::new(&self.torrent.info_hash, extensions);

        let mut stream = self.peer_connect(peer_ip_addr, peer_port)?;

        if let Err(write_err) = stream.write_all(&handshake.to_bytes()) {
            println!("Failed to write handshake message to peer: {write_err}");
            return None;
        }

        let peer_handshake = Handshake::from_stream(&mut stream)?;

        println!("Peer ID: {}", hex::encode(&peer_handshake.peer_id));
        println!("Extensions: {}", peer_handshake.extensions);

        Some((stream, peer_handshake))
    }

    fn read_bitfield(&self, mut stream: TcpStream) -> Option<(TcpStream, Bitfields)> {
        let Some(bitfield) = Bitfields::from_stream(&mut stream) else {
            println!("Failed to read bitfield message");
            return None;
        };

        Some((stream, bitfield))
    }

    fn exchange_ext_hshake(&self, mut stream: TcpStream, peer_hshake: Handshake, bitfield: Bitfields,) -> Option<(TcpStream, ExtHandshake, Bitfields)> {
        if !peer_hshake.extensions {
            println!("Peer doesn't support extensions");
            return None;
        }

        let extension = ExtHandshake::new();
        if let Err(e) = stream.write_all(&extension.to_bytes()) {
            println!("Failed to write extension message: {e}");
            return None;
        }

        let Some(peer_extension) = ExtHandshake::from_stream(&mut stream) else {
            println!("Failed to read extension message");
            return None;
        };

        let Some(id) = peer_extension.metadata_id() else {
            println!("Failed to get metadata ID.");
            return None;
        };

        println!("Peer Metadata Extension ID: {id}");

        Some((stream, peer_extension, bitfield))
    }

    fn send_ext_request( &mut self, mut stream: TcpStream, ext_hshake: ExtHandshake, bitfield: Bitfields,) -> Option<(TcpStream, Bitfields)> {
        let id = ext_hshake.metadata_id()?;

        let ext_rq = ExtRequest::new(id);

        if let Err(e) = stream.write_all(&ext_rq.to_bytes()) {
            println!("Failed to send extension request: {e}");
            return None;
        }

        let Some(ext_data) = ExtData::from_stream(&mut stream) else {
            println!("Failed to read ext-data message.");
            return None;
        };

        self.update_torrent(&ext_data);

        self.torrent.print();

        //ext_data.print();

        Some((stream, bitfield))
    }

    fn interested_unchoke(&self, mut stream: TcpStream, bitfield: Bitfields) -> Option<TcpStream> {
        if bitfield.count() != (self.torrent.pieces.len() as u32) {
            println!("All pieces aren't availabe with the peer. Returning.");
            return None;
        }

        if self.write_interested_msg(&mut stream).is_none() {
            println!("Failed to write interested message");
            return None;
        }

        if self.read_unchoke_msg(&mut stream).is_none() {
            println!("Failed to read unchoke message");
            return None;
        }

        Some(stream)
    }

    fn download_piece(&self, stream: &mut TcpStream, piece_index: u32) -> Option<Vec<u8>> {
        let mut piece_length = self.torrent.piece_length;
        if piece_index == (self.torrent.pieces.len() - 1) as u32 {
            let calculated = (self.torrent.pieces.len() as i64) * self.torrent.piece_length;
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

        let received_hash = hex::encode(&sha1_obj.to_bytes());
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

    /* Part-02 */
    pub fn till_handshake_exchange(&self, extensions: bool) -> Option<(TcpStream, Handshake)> {
        let Some(peers) = self.fetch_peers() else {
            println!("Failed to fetch peers");
            return None;
        };

        let Some(peer) = peers.first() else {
            println!("Peers list is empty");
            return None;
        };

        let peer_ip_port = format!("{}:{}", peer.0, peer.1);

        self.exchange_handshake(&peer_ip_port, extensions)
    }

    pub fn till_bitfield_message(&self, extensions: bool,) -> Option<(TcpStream, Handshake, Bitfields)> {
        let Some((stream, peer_handshake)) = self.till_handshake_exchange(extensions) else {
            println!("Failed to exchange handshake message with peer");
            return None;
        };

        let Some((stream, bitfield)) = self.read_bitfield(stream) else {
            println!("Failed to read bitfield message");
            return None;
        };

        Some((stream, peer_handshake, bitfield))
    }

    pub fn till_exchange_ext_hshake(&self, extensions: bool,) -> Option<(TcpStream, ExtHandshake, Bitfields)> {
        let Some((stream, peer_handshake, bitfield)) = self.till_bitfield_message(extensions)
        else {
            println!("Failed to exchange bitfield message");
            return None;
        };

        if extensions {
            self.exchange_ext_hshake(stream, peer_handshake, bitfield)
        } else {
            Some((stream, ExtHandshake::new(), bitfield))
        }
    }

    pub fn till_send_ext_request(&mut self, extensions: bool) -> Option<(TcpStream, Bitfields)> {
        let (stream, ext_hshake, bitfield) = self.till_exchange_ext_hshake(extensions)?;

        if extensions {
            self.send_ext_request(stream, ext_hshake, bitfield)
        } else {
            Some((stream, bitfield))
        }
    }

    fn till_prepare_for_download(&mut self, extensions: bool) -> Option<TcpStream> {
        let Some((stream, bitfield)) = self.till_send_ext_request(extensions) else {
            println!("Failed to exchange handshake/bitfield message");
            return None;
        };

        /*
        let Some((stream, _peer_handshake, bitfield)) = self.till_bitfield_message(extensions) else {
            println!("Failed to exchange handshake/bitfield message");
            return None;
        };
        */

        self.interested_unchoke(stream, bitfield)
    }

    fn till_handle_download_piece_02(&mut self, piece_index: u32, extensions: bool) -> Option<Vec<u8>> {
        let mut stream = self.till_prepare_for_download(extensions)?;

        self.download_piece(&mut stream, piece_index)
    }

    pub fn till_handle_download_piece(&mut self, output_filename: &str, piece_index: u32, extensions: bool,) {
        let Some(piece) = self.till_handle_download_piece_02(piece_index, extensions) else {
            println!("Failed to get the piece for index {piece_index}");
            return;
        };

        let append = false;
        if self.write_piece(&piece, output_filename, append).is_none() {
            println!("Failed to write piece to output file");
        }
    }

    pub fn till_handle_download(&mut self, output_filename: &str) -> Option<()> {
        let extensions = false;
        let mut stream = self.till_prepare_for_download(extensions)?;

        let n_pieces = self.torrent.pieces.len();
        for piece_index in 0..n_pieces {
            let Some(piece) = self.download_piece(&mut stream, piece_index as u32) else {
                //let Some(piece) = self.handle_download_piece_02(i as u32) else {
                println!("Failed to download piece-{}", piece_index);
                return None;
            };
            println!("Downloaded piece-{piece_index}, len: {}", piece.len());
            self.write_piece(&piece, output_filename, true);
        }

        Some(())
    }

    /* Part-03 */
    fn update_torrent(&mut self, ext_data: &ExtData) {
        let BDict((ref kv, _completed)) = ext_data.metadata_contents else {
            return;
        };

        for (k, v) in kv {
            match k.as_str() {
                "length" => {
                    let BInt(len) = v else {
                        continue;
                    };
                    self.torrent.length = *len;
                }
                "piece length" => {
                    let BInt(len) = v else {
                        continue;
                    };
                    self.torrent.piece_length = *len;
                }
                "pieces" => Torrent::add_pieces(&mut self.torrent.pieces, v),
                _ => {}
            }
        }
    }

    fn write_piece(&self, piece: &[u8], output_filename: &str, append: bool) -> Option<()> {
        /* TODO: create file separately. Don't open file for each append. Use same handle.
         * Handle case where file may already exist.
         */
        //println!("Output_filename: {output_filename}");
        let Some(parent_dir) = Path::new(output_filename).parent() else {
            println!("Failed to get parent directory of {output_filename}");
            return None;
        };
        //println!("parent_dir: {parent_dir:?}");

        if parent_dir != ""
            && let Err(e) = DirBuilder::new().recursive(true).create(parent_dir)
        {
            println!("Failed to create directory: {parent_dir:?}: {e}");
            return None;
            //println!("Created directory: {parent_dir:?}");
        }
        //println!("Directory: {parent_dir:?} exists");

        let mut f = match OpenOptions::new()
            .create(true)
            .write(true)
            .append(append)
            .open(output_filename)
        {
            Ok(f) => f,
            Err(e) => {
                println!("Failed to open file: {output_filename} for writing: {e}");
                return None;
            }
        };

        if let Err(e) = f.write_all(piece) {
            println!("Failed to write received piece to file: {e}");
            return None;
        }

        Some(())
    }

    fn read_unchoke_msg(&self, stream: &mut TcpStream) -> Option<Unchoke> {
        Unchoke::from_stream(stream)
    }

    fn write_req_msg( &self, stream: &mut TcpStream, index: u32, begin: u32, length: u32,) -> Option<()> {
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
        let block_size: u32 = 16 * 1024;
        let mut end = block_size;

        while end <= piece_length {
            begin_length_pairs.push((start, block_size));
            start = end;
            end += block_size;
        }
        if end > piece_length {
            end -= block_size;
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

    fn read_msg_hdr(&self, stream: &mut TcpStream) -> Option<(u32, u8)> {
        let mut msg_length_bytes = [0_u8; 4];
        if let Err(e) = stream.read_exact(&mut msg_length_bytes) {
            println!(
                "Failed to read msg length for msg header: {e}, {:?}",
                msg_length_bytes
            );
            let mut buf = Vec::<u8>::new();
            let sz_res = stream.read(&mut buf);
            println!("sz_res: {sz_res:?}, buf: {buf:?}");
            return None;
        }
        println!("read_msg_hdr(): Msg-length: {:?}", msg_length_bytes);
        let msg_length = u32::from_be_bytes(msg_length_bytes);

        let mut msg_type = [0_u8; 1];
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
            Err(e) => {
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

        let Some(port_str) = peer_ip_port.get(port_idx + 1..) else {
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

    fn parse_ip_port_bytes<'a>( &self, peer_ip_port_bytes: &'a [u8],) -> Option<(&'a [u8], Ipv4Addr, u16)> {
        let mut remaining = peer_ip_port_bytes;

        let Some(peer_ip_bytes) = remaining.get(0..4) else {
            return None;
        };
        let Some(rem) = remaining.get(4..) else {
            return None;
        };
        remaining = rem;

        let mut peer_ip_array: [u8; 4] = [0, 0, 0, 0];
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

        let mut peer_port_array: [u8; 2] = [0, 0];
        for i in 0..2 {
            peer_port_array[i] = *peer_port_bytes.get(i).unwrap();
        }
        let port_number = u16::from_be_bytes(peer_port_array);

        Some((remaining, peer_ip_addr, port_number))
    }

    fn prepare_tracker_url(&self) -> Option<Url> {
        let hash_string = percent_encoding::percent_encode(
            &self.torrent.info_hash,
            percent_encoding::NON_ALPHANUMERIC,
        )
        .to_string();

        let tracker_url = format!("{}?info_hash={hash_string}", self.torrent.tracker_url);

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

            let mut remaining: &[u8] = peers;
            while !remaining.is_empty() {
                let Some((rem, peer_ip_addr, peer_port)) = self.parse_ip_port_bytes(remaining)
                else {
                    break;
                };
                remaining = rem;

                peer_details.push((peer_ip_addr, peer_port));
            }
        }

        Some(peer_details)
    }
}
