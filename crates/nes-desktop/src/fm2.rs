use base64::{Engine, engine::general_purpose::STANDARD};
use md5::{Digest, Md5};
use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Frame {
    pub reset: bool,
    pub keys: u8, // bit 7..0 = R L D U T S B A
}

pub fn header_value(path: &str, key: &str) -> Result<Option<String>, &'static str> {
    const ERR: &str = "failed to load fm2 file";

    let mut reader = BufReader::new(File::open(path).map_err(|_| ERR)?);
    let mut line = Vec::new();

    loop {
        // peek first, so input data is never read into `line`
        let next = reader.fill_buf().map_err(|_| ERR)?.first().copied();
        if matches!(next, None | Some(b'|')) {
            return Ok(None);
        }

        line.clear();
        reader.read_until(b'\n', &mut line).map_err(|_| ERR)?;

        let text = String::from_utf8_lossy(&line);
        if let Some((k, v)) = text.trim().split_once(' ')
            && k == key
        {
            return Ok(Some(v.to_string()));
        }
    }
}

pub fn is_pal(path: &str) -> Result<bool, &'static str> {
    Ok(header_value(path, "palFlag")?.as_deref() == Some("1"))
}

pub fn verify_checksum(path: &str, rom: &[u8]) -> Result<(), &'static str> {
    let encoded = header_value(path, "romChecksum")?.ok_or("fm2 has no rom checksum")?;
    let expected = STANDARD
        .decode(encoded.strip_prefix("base64:").ok_or("bad checksum")?)
        .map_err(|_| "bad fm2 rom checksum")?;

    // skip the 16-byte header, plus the 512-byte trainer if there is one
    let has_trainer = rom.get(6).is_some_and(|flags| flags & 0x04 != 0);
    let start = if has_trainer { 16 + 512 } else { 16 };
    let data = rom.get(start..).ok_or("rom is too short")?;

    if Md5::digest(data).as_slice() != expected {
        return Err("rom does not match the fm2 checksum");
    }
    Ok(())
}

pub fn load(path: &str) -> Result<Vec<Frame>, &'static str> {
    let text = fs::read_to_string(path).map_err(|_| "failed to load fm2 file")?;

    text.lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            let mut fields = line.split('|').skip(1);
            let commands: u8 = fields
                .next()
                .and_then(|c| c.parse().ok())
                .ok_or("bad fm2 command field")?;
            let pad = fields.next().ok_or("missing fm2 input field")?;
            let keys = pad
                .bytes()
                .fold(0, |acc, b| (acc << 1) | u8::from(b != b'.' && b != b' '));

            Ok(Frame {
                reset: commands & 1 != 0,
                keys,
            })
        })
        .collect()
}
