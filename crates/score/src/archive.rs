//! The zip form: reading a compressed score, and writing stored zips.
//! Read only the two named entries, entirely in memory. Never extract paths.
use super::*;

const BAD: &str = "This compressed score is damaged, encrypted or uses an unsupported ZIP format.";

fn take(bytes: &[u8], start: usize, count: usize) -> Result<&[u8]> {
    bytes.get(start..start.checked_add(count).ok_or(BAD)?).ok_or(BAD)
}

fn word(bytes: &[u8], start: usize) -> Result<usize> {
    let pair = take(bytes, start, 2)?;
    Ok(u16::from_le_bytes([pair[0], pair[1]]) as usize)
}

fn long(bytes: &[u8], start: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(take(bytes, start, 4)?.try_into().map_err(|_| BAD)?) as usize)
}

pub(super) fn read(bytes: &[u8]) -> Result<Vec<u8>> {
    let end = bytes.windows(4).rposition(|s| s == b"PK\x05\x06").ok_or(BAD)?;
    let count = word(bytes, end + 10)?;
    if count > 128 || end + 22 + word(bytes, end + 20)? != bytes.len() {
        return Err(LIMIT);
    }
    let mut at = long(bytes, end + 16)?;
    let mut total = 0usize;
    let mut entries = BTreeMap::new();
    for _ in 0..count {
        let head = take(bytes, at, 46)?;
        if !head.starts_with(b"PK\x01\x02") || word(head, 8)? & 1 != 0 {
            return Err(BAD);
        }
        let size = long(head, 24)?;
        let packed = long(head, 20)?;
        total = total.checked_add(size).ok_or(LIMIT)?;
        if total > EXPANDED || packed > bytes.len() || size > packed.saturating_mul(200) {
            return Err("This ZIP would expand too much. Try an uncompressed MusicXML file.");
        }
        let name = take(bytes, at + 46, word(head, 28)?)?;
        if entries.insert(name, (head, packed, size)).is_some() {
            return Err(BAD);
        }
        at += 46 + name.len() + word(head, 30)? + word(head, 32)?;
    }
    let extract = |name: &str| -> Result<Vec<u8>> {
        let &(head, packed, size) = entries.get(name.as_bytes()).ok_or(BAD)?;
        let offset = long(head, 42)?;
        let local = take(bytes, offset, 30)?;
        if !local.starts_with(b"PK\x03\x04") {
            return Err(BAD);
        }
        let start = offset + 30 + word(local, 26)? + word(local, 28)?;
        let data = take(bytes, start, packed)?;
        let out = match word(head, 10)? {
            0 if size == packed => data.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(data, size).map_err(|_| BAD)?,
            _ => return Err(BAD),
        };
        if out.len() != size || crc32(&out) as usize != long(head, 16)? {
            return Err(BAD);
        }
        Ok(out)
    };
    let manifest = extract("META-INF/container.xml")?;
    let doc = xml::document(&manifest)?;
    let name = doc.descendants().find(|n| n.has_tag_name("rootfile")).and_then(|n| n.attribute("full-path")).ok_or(BAD)?;
    extract(name)
}

/// The CRC-32 a zip file checks each entry with (the IEEE polynomial, reflected).
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, slot) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *slot = c;
    }
    let mut crc = !0u32;
    for &b in bytes {
        crc = table[((crc ^ u32::from(b)) & 0xff) as usize] ^ (crc >> 8);
    }
    !crc
}

/// A zip of the named files, stored. Names are UTF-8; the date is the format's earliest, 1 January 1980, so the
/// same song always makes the same file.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    const DATE: u16 = (1 << 5) | 1;
    const UTF8: u16 = 1 << 11;
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        let shared = |to: &mut Vec<u8>| {
            to.extend_from_slice(&20u16.to_le_bytes());
            to.extend_from_slice(&UTF8.to_le_bytes());
            to.extend_from_slice(&0u16.to_le_bytes());
            to.extend_from_slice(&0u16.to_le_bytes());
            to.extend_from_slice(&DATE.to_le_bytes());
            to.extend_from_slice(&crc.to_le_bytes());
            to.extend_from_slice(&size.to_le_bytes());
            to.extend_from_slice(&size.to_le_bytes());
            to.extend_from_slice(&(name.len() as u16).to_le_bytes());
            to.extend_from_slice(&0u16.to_le_bytes());
        };
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        shared(&mut out);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        directory.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        directory.extend_from_slice(&20u16.to_le_bytes());
        shared(&mut directory);
        // No comment, disk 0, no attributes, then where the entry starts.
        directory.extend_from_slice(&[0; 10]);
        directory.extend_from_slice(&offset.to_le_bytes());
        directory.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    let entries = files.len() as u16;
    out.extend_from_slice(&directory);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&entries.to_le_bytes());
    out.extend_from_slice(&entries.to_le_bytes());
    out.extend_from_slice(&(directory.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}
