#![allow(dead_code)]
use std::string::ToString;

use clap::error::ErrorKind::*;
use clap::{Args, Parser, Subcommand};

pub mod bencode;
use bencode::BValue;
use bencode::BValueMethods;

pub mod torrent;
use torrent::Torrent;

pub mod torrent_client;
use torrent_client::TorrentClient;

fn handle_decode(encoded_value: &String) {
    let (_remaining, decoded_value) = BValue::decode_value(encoded_value.as_bytes());

    println!("{}", decoded_value.to_string());
}

fn handle_magnet_parse(link: &String) {
    let Some(torrent) = Torrent::from_uri(&link) else {
        return;
    };

    println!("Tracker URL: {}", torrent.tracker_url);
    println!("Info Hash: {}", hex::encode(&torrent.info_hash));
}

fn handle_magnet_handshake(link: &String) {
    let Some(torrent) = Torrent::from_uri(&link) else {
        return;
    };

    let torrent_client = TorrentClient { torrent };

    torrent_client.till_exchange_ext_hshake(true);
}

fn handle_magnet_info(link: &String) {
    let Some(torrent) = Torrent::from_uri(&link) else {
        return;
    };

    let mut torrent_client = TorrentClient { torrent };

    //let extensions = true;
    torrent_client.till_send_ext_request(true);
}

fn handle_magnet_download_piece(filename: &str, link: &str, index: u32) {
    let Some(torrent) = Torrent::from_uri(&link) else {
        return;
    };

    let mut torrent_client = TorrentClient { torrent };

    let extensions = true;
    torrent_client.till_handle_download_piece(filename, index, extensions);
}

fn handle_magnet_download(filename: &str, link: &str) {
    let Some(torrent) = Torrent::from_uri(&link) else {
        return;
    };

    let mut torrent_client = TorrentClient { torrent };

    let extensions = true;
    torrent_client.till_handle_download(filename, extensions);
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
    Peers(InfoArgs),

    ///Print PeerID fetched during a handshake
    Handshake(HandshakeArgs),

    ///Download one piece of the file
    #[command(name = "download_piece")]
    DownloadPiece(DownloadPieceArgs),

    ///Download the whole file
    Download(DownloadArgs),

    ///Parse Magnet link
    #[command(name = "magnet_parse")]
    MagnetParse(MagnetParseArgs),

    ///Print PeerID fetched during a handshake using a Magnet URI
    #[command(name = "magnet_handshake")]
    MagnetHandshake(MagnetParseArgs),

    ///Print torrent info starting from a Magnet URI
    #[command(name = "magnet_info")]
    MagnetInfo(MagnetParseArgs),

    ///Download one piece of the file using a magnet link
    #[command(name = "magnet_download_piece")]
    MagnetDownloadPiece(MagnetDownloadPieceArgs),

    ///Download the whole file using a magnet link
    #[command(name = "magnet_download")]
    MagnetDownload(MagnetDownloadArgs),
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

/*
#[derive(Args, Debug)]
struct PeersArgs {
    ///Torrent file
    file_name: String,
}
*/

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

#[derive(Args, Debug)]
struct MagnetParseArgs {
    ///Magnet link
    link: String,
}

#[derive(Args, Debug)]
struct MagnetDownloadPieceArgs {
    #[arg(short = 'o', long)]
    ///Output filename
    output_filename: String,

    ///Magnet URI
    link: String,

    ///Piece index
    piece_index: u32,
}

#[derive(Args, Debug)]
struct MagnetDownloadArgs {
    #[arg(short = 'o', long)]
    ///Output filename
    output_filename: String,

    ///Magnet URI
    link: String,
}

/*
#[derive(Args, Debug)]
struct MagnetHandshakeArgs {
    ///Magnet link
    link: String,
}
*/

fn main() {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            match e.kind() {
                DisplayHelp => {
                    print!("{e}");
                }
                _ => {
                    println!("Failed to parse arguments: {e}");
                }
            }
            return;
        }
    };

    match cli.command {
        Commands::Decode(args) => handle_decode(&args.value),
        Commands::Info(info_args) => {
            let Some(torrent) = Torrent::new(&info_args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient { torrent };

            torrent_client.print_info();
        }
        Commands::Peers(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient { torrent };

            torrent_client.fetch_peers();
        }
        Commands::Handshake(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let torrent_client = TorrentClient { torrent };

            torrent_client.exchange_handshake(&args.peer_ip_port, false);
        }
        Commands::DownloadPiece(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let mut torrent_client = TorrentClient { torrent };

            torrent_client.till_handle_download_piece(
                &args.output_filename,
                args.piece_index,
                false,
            );
        }
        Commands::Download(args) => {
            let Some(torrent) = Torrent::new(&args.file_name) else {
                return;
            };

            let mut torrent_client = TorrentClient { torrent };

            torrent_client.till_handle_download(&args.output_filename, false);
        }
        Commands::MagnetParse(args) => handle_magnet_parse(&args.link),
        Commands::MagnetHandshake(args) => handle_magnet_handshake(&args.link),
        Commands::MagnetInfo(args) => handle_magnet_info(&args.link),
        Commands::MagnetDownloadPiece(args) => {
            handle_magnet_download_piece(&args.output_filename, &args.link, args.piece_index)
        },
        Commands::MagnetDownload(args) => {
            handle_magnet_download(&args.output_filename, &args.link)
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
    assert_eq!(
        String::from_utf8(buff).unwrap(),
        "12:Hello world!".to_string()
    );
}

#[test]
fn test_encode_bytes() {
    let mut buff = Vec::<u8>::new();
    let v: Vec<u8> = vec![25, 33, 33, 225, 133, 1, 2, 9];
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
    assert_eq!(
        String::from_utf8(buff).unwrap(),
        "li500e5:Helloe".to_string()
    );

    let mut buff = Vec::<u8>::new();
    let v_02 = v.clone();
    let bv_03 = BList((v_02, true));
    v.push(bv_03);

    encode_list(&v, &mut buff);
    assert_eq!(
        String::from_utf8(buff).unwrap(),
        "li500e5:Helloli500e5:Helloee".to_string()
    )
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
    assert_eq!(
        String::from_utf8(buff).unwrap(),
        "d5:firsti896e6:second5:Helloe".to_string()
    );
}
