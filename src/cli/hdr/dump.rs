use std::{
    fs,
    path::Path
    };

use anyhow::{Error, Result};
use thiserror::Error;

#[derive(Error, Debug)]
enum DumpError {
    #[error("uni-kk hdr dump : File not found.")]
    FileNotFound,

    #[error("uni-kk hdr dump : Not a .gba file.")]
    NotGbaFile,

    #[error("uni-kk hdr dump : Can't read file.")]
    CantReadFile,

    #[error("uni-kk hdr dump: Invalid file, parsing failed.")]
    InvalidFile
}

fn sum_bytes_value(slice: &[u8]) -> u32
{
    let mut sum: u32 = 0;

    for byte in slice {
        sum += u32::from(*byte);
    }
    return sum;
}

fn decode_unique_gcode(raw: u8) -> &'static str
{
    let uchar = char::from(raw);

    match uchar {
        'A' => { return "2001..2003 (old)"}
        'B' => { return "2003.. (new)"}
        'C' => { return "even newer (compared to 2003..)"}
        'F' => { return "Famicom/Classic NES Series"}
        'K' => { return "Yoshi and Koro Koro Puzzle"}
        'P' => { return "e-Reader"}
        'R' => { return "Warioware Twisted"}
        'U' => { return "Boktai 1 and 2"}
        'V' => { return "Drill Dozer"}

        _ => {return "Unknown"}
    }
}

fn decode_language(raw: u8) -> &'static str
{
    let lchar = char::from(raw);

    match lchar {
        'J' => { return "Japan"}
        'P' => { return "Europe/Elsewhere"}
        'F' => { return "French"}
        'S' => { return "Spanish"}
        'E' => { return "USA/English"}
        'D' => { return "German"}
        'I' => { return "Italian"}

        _ => { return "Unknown"}
    }
}

fn decode_maker_code(raw: &[u8]) -> &'static str
{
    let ascii_code = str::from_utf8(raw);

    match ascii_code {
        Ok(ascii_str) => {
            match ascii_str {
                "00" => { return "none"}
                "01" => { return "Nintendo R&D1"}
                "08" => { return "Capcom"}
                _n @ ("13" | "69") => { return "Electronic Arts"}
                "18" => { return "Hudson Soft"}
                "19" => { return "b-ai"}
                "20" => { return "kss"}
                "22" => { return "pow"}
                "24" => { return "PCM Complete"}
                "25" => { return "san-x"}
                "28" => { return "Kemco Japan"}
                "29" => { return "seta"}
                "30" => { return "Viacom"}
                "31" => { return "Nintendo"}
                "32" => { return "Bandai"}
                _n @ ("33" | "93") => { return "Ocean/Acclaim"}
                "34" => { return "Konami"}
                "35" => { return "Hector"}
                "37" => { return "Taito"}
                "38" => { return "Hudson"}
                "39" => { return "Banpresto"}
                "41" => { return "Ubi Soft"}
                "42" => { return "Atlus"}
                "44" => { return "Malibu"}
                "46" => { return "angel"}
                "47" => { return "Bullet-Proof"}
                "49" => { return "irem"}
                "50" => { return "Absolute"}
                "51" => { return "Acclaim"}
                "52" => { return "Activision"}
                "53" => { return "American sammy"}
                "54" => { return "Konami"}
                "55" => { return "Hi tech entertainment"}
                "56" => { return "LJN"}
                "57" => { return "Matchbox"}
                "58" => { return "Mattel"}
                "59" => { return "Milton Bradley"}
                "60" => { return "Titus"}
                "61" => { return "Virgin"}
                "64" => { return "LucasArts"}
                "67" => { return "Ocean"}
                "70" => { return "Infogrames"}
                "71" => { return "Interplay"}
                "72" => { return "Broderbund"}
                "73" => { return "sculptured"}
                "75" => { return "sci"}
                "78" => { return "THQ"}
                "79" => { return "Accolade"}
                "80" => { return "misawa"}
                "83" => { return "lozc"}
                "86" => { return "tokuma shoten i*"}
                "87" => { return "tsukuda ori*"}
                "91" => { return "Chunsoft"}
                "92" => { return "Video System"}
                "95" => { return "Varie"}
                "96" => { return "Yonezawa/s'pal"}
                "97" => { return "Kaneko"}
                "99" => { return "Pack in soft"}
                "A4" => { return "Konami (Yu-Gi-Oh!)"}
                _ => { return "Unknown"}
                }
            }
        Err(_) => { return "Unknown"}
    }
}

fn validate_checksum(raw_header: &Vec<u8>) -> i32
{
    let mut check: i32 = 0;

    for i in &raw_header[0xA0..0xBD] {
        check = (check - i32::from(*i) - 1) & 0xFF;
    }
    return (check - 0x19) & 0xFF;
}

const NINTENDO_LOGO: [u8; 156] =   [0x24, 0xff, 0xae, 0x51, 0x69, 0x9a, 0xa2, 0x21, 0x3d, 0x84, //
                                    0x82, 0x0a, 0x84, 0xe4, 0x09, 0xad, 0x11, 0x24, 0x8b, 0x98, //
                                    0xc0, 0x81, 0x7f, 0x21, 0xa3, 0x52, 0xbe, 0x19, 0x93, 0x09, //
                                    0xce, 0x20, 0x10, 0x46, 0x4a, 0x4a, 0xf8, 0x27, 0x31, 0xec, //
                                    0x58, 0xc7, 0xe8, 0x33, 0x82, 0xe3, 0xce, 0xbf, 0x85, 0xf4, //
                                    0xdf, 0x94, 0xce, 0x4b, 0x09, 0xc1, 0x94, 0x56, 0x8a, 0xc0, //
                                    0x13, 0x72, 0xa7, 0xfc, 0x9f, 0x84, 0x4d, 0x73, 0xa3, 0xca, //
                                    0x9a, 0x61, 0x58, 0x97, 0xa3, 0x27, 0xfc, 0x03, 0x98, 0x76, //
                                    0x23, 0x1d, 0xc7, 0x61, 0x03, 0x04, 0xae, 0x56, 0xbf, 0x38, //
                                    0x84, 0x00, 0x40, 0xa7, 0x0e, 0xfd, 0xff, 0x52, 0xfe, 0x03, //
                                    0x6f, 0x95, 0x30, 0xf1, 0x97, 0xfb, 0xc0, 0x85, 0x60, 0xd6, //
                                    0x80, 0x25, 0xa9, 0x63, 0xbe, 0x03, 0x01, 0x4e, 0x38, 0xe2, //
                                    0xf9, 0xa2, 0x34, 0xff, 0xbb, 0x3e, 0x03, 0x44, 0x78, 0x00, //
                                    0x90, 0xcb, 0x88, 0x11, 0x3a, 0x94, 0x65, 0xc0, 0x7c, 0x63, //
                                    0x87, 0xf0, 0x3c, 0xaf, 0xd6, 0x25, 0xe4, 0x8b, 0x38, 0x0a, //
                                    0xac, 0x72, 0x21, 0xd4, 0xf8, 0x07 ];


struct Header<'a> {
    entry_point: &'a[u8],
    logo: &'a[u8],
    title: &'a[u8],
    game_code: &'a[u8],
    maker_code: &'a[u8],
    fixed_value: u8,
    main_unit_code: u8,
    device_type: u8,
    reserved_area: &'a[u8],
    software_version: u8,
    checksum: u8,
    reserved_area_end: &'a[u8]
}

fn display_header(header_data: Header, filename: &String, raw_header: &Vec<u8>) -> Result<()>
{
    println!("{}:", filename);

    let is_entrypoint_valid = header_data.entry_point[1] == 0xb;
    let is_logo_valid = header_data.logo == NINTENDO_LOGO;
    let is_fixed_value_valid = header_data.fixed_value == 0x96;
    let is_reserved_area_valid = sum_bytes_value(header_data.reserved_area) == 0;

    let check = validate_checksum(raw_header);
    let is_checksum_valid = i32::from(header_data.checksum) == check;

    let is_end_reserved_valid = sum_bytes_value(header_data.reserved_area_end) == 0;

    println!("Entrypoint:");
    println!("  valid: {}", if is_entrypoint_valid {"valid"} else {"invalid"});
    println!("  raw: 0x{:x}{:x}{:x}", header_data.entry_point[0], header_data.entry_point[1], header_data.entry_point[2]);
    println!("  opcode: {:x} {:x}", header_data.entry_point[1], sum_bytes_value(&header_data.entry_point[2..4]));

    println!("Nintendo logo:");
    println!("  status: {}", if is_logo_valid {"valid"} else {"invalid"});

    println!("Game title: {:?}", str::from_utf8(header_data.title));

    println!("Game code:");
    println!("  code: {:?}", str::from_utf8(header_data.game_code));
    println!("  type: {}", decode_unique_gcode(header_data.game_code[0]));
    println!("  language: {}", decode_language(header_data.game_code[3]));

    println!("Maker code:");
    println!("  id: {:?}", str::from_utf8(header_data.maker_code));
    println!("  developer: {}", decode_maker_code(header_data.maker_code));

    println!("Fixed value: {} ({:x}h)", if is_fixed_value_valid {"valid"} else {"invalid"}, header_data.fixed_value);

    println!("Unit code: {}", header_data.main_unit_code);

    println!("Device type: {:x}h", header_data.device_type);

    println!("Reserved area: {}", if is_reserved_area_valid {"valid"} else {"invalid"});

    println!("Software version: {}h", header_data.software_version);

    println!("Checksum:");
    println!("  valid: {}", if is_checksum_valid {"valid"} else {"invalid"});
    println!("  rom: {:x}", header_data.checksum);
    println!("  our: {:x}", check);

    println!("Final reserved area: {}\n", if is_end_reserved_valid {"valid"} else {"invalid"});

    if is_entrypoint_valid && is_logo_valid && is_fixed_value_valid && is_reserved_area_valid
        && is_checksum_valid && is_end_reserved_valid {
            println!("uni-kk declares this cartridge header valid.");
        } else {
            println!("uni-kk declares this cartridge header invalid.");
        }

    return Ok(());
}

fn slice_file_content(file_content: &Vec<u8>) -> Result<Header<'_>, Error>
{
    let rom_header = Header { entry_point: &file_content[0..4],
                                    logo: &file_content[4..160],
                                    title: &file_content[160..172],
                                    game_code: &file_content[172..176],
                                    maker_code: &file_content[176..178],
                                    fixed_value: file_content[178],
                                    main_unit_code: file_content[179],
                                    device_type: file_content[180],
                                    reserved_area: &file_content[181..188],
                                    software_version: file_content[188],
                                    checksum: file_content[189],
                                    reserved_area_end: &file_content[190..192]};

    return Ok(rom_header);
}

pub fn dump_cart(filename: &String) -> Result<()>
{
    if filename.ends_with(".gba") == false {
        return Err(DumpError::NotGbaFile.into());
    }

    let file_path = Path::new(filename);

    if file_path.exists() == false {
        return Err(DumpError::FileNotFound.into());
    }

    let content = fs::read(file_path);

    match content {
        Ok(file_content) => {
            let file_header = slice_file_content(&file_content);
            match file_header {
                Ok(header) => { return display_header(header, filename, &file_content)}
                Err(_) => { return Err(DumpError::InvalidFile.into())}
            }
        }
        Err(_) => { return Err(DumpError::CantReadFile.into())}
    }
}
