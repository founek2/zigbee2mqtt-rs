//! OTA upgrade files (zigbee-herdsman `ota.ts`): validation, parsing and the image blocks sent
//! to a device.

use anyhow::{Result, anyhow, ensure};
use sha2::{Digest, Sha512};

use crate::protocol::ota::{cmd, status};
use crate::protocol::zcl::Reader;

/// `UPGRADE_FILE_IDENTIFIER` (uint32 LE 0x0BEEF11E)
const FILE_IDENTIFIER: [u8; 4] = [0x1e, 0xf1, 0xee, 0x0b];

pub(super) mod manufacturer {
    pub const LEGRAND: u16 = 0x1021;
    pub const DRESDEN_ELEKTRONIK: u16 = 0x1135;
    pub const INSTA: u16 = 0x117a;
    pub const BOSCH: u16 = 0x1209;
    pub const COOLKIT: u16 = 0x1286;
}

/// A parsed OTA upgrade file (only what the transfer needs).
#[derive(Debug, Clone)]
pub struct Image {
    pub manufacturer_code: u16,
    pub image_type: u16,
    pub file_version: u32,
    pub total_size: u32,
    /// the file from the identifier up to `total_size`
    pub raw: Vec<u8>,
}

/// `validateFirmware`: checks the SHA-512 of the whole file and strips anything before the
/// upgrade file identifier (manufacturer specific headers).
pub fn validate_firmware<'a>(file: &'a [u8], sha512: Option<&str>) -> Result<&'a [u8]> {
    let start = file
        .windows(4)
        .position(|w| w == FILE_IDENTIFIER)
        .ok_or_else(|| anyhow!("Not a valid OTA file"))?;
    if let Some(expected) = sha512 {
        let actual = hex::encode(Sha512::digest(file));
        ensure!(
            actual.eq_ignore_ascii_case(expected),
            "File checksum validation failed"
        );
    }
    Ok(&file[start..])
}

/// `parseOtaImage`: header and sub-element sizes must add up.
pub fn parse_image(buf: &[u8]) -> Result<Image> {
    ensure!(
        buf.len() >= 56 && buf[..4] == FILE_IDENTIFIER,
        "Not a valid OTA file"
    );
    let u16_at = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
    let header_length = usize::from(u16_at(6));
    let total_size = u32_at(52);
    let total = total_size as usize;
    ensure!(
        total <= buf.len() && header_length <= total,
        "OTA file is truncated"
    );
    let mut position = header_length;
    while position < total {
        ensure!(position + 6 <= buf.len(), "Size mismatch");
        let tag = u16_at(position);
        let length = u32_at(position + 2) as usize;
        // Telink AES tag: 2 extra bytes before the data
        position += length + if tag == 0xf000 { 8 } else { 6 };
    }
    ensure!(position == total, "Size mismatch");
    Ok(Image {
        manufacturer_code: u16_at(10),
        image_type: u16_at(12),
        file_version: u32_at(14),
        total_size,
        raw: buf[..total].to_vec(),
    })
}

/// An Image Block / Page Request.
#[derive(Debug, Clone, Copy)]
pub(super) struct BlockRequest {
    manufacturer_code: u16,
    image_type: u16,
    file_version: u32,
    pub(super) file_offset: u32,
    maximum_data_size: u8,
    /// page requests only
    pub(super) page_size: u16,
}

impl BlockRequest {
    pub(super) fn parse(command: u8, p: &[u8]) -> Result<Self> {
        let mut r = Reader::new(p);
        let short = || anyhow!("short block request");
        let _field_control = r.u8().ok_or_else(short)?;
        let manufacturer_code = r.u16().ok_or_else(short)?;
        let image_type = r.u16().ok_or_else(short)?;
        let file_version = r.u32().ok_or_else(short)?;
        let file_offset = r.u32().ok_or_else(short)?;
        let maximum_data_size = r.u8().ok_or_else(short)?;
        let page_size = if command == cmd::IMAGE_PAGE_REQUEST {
            r.u16().ok_or_else(short)?
        } else {
            0
        };
        Ok(Self {
            manufacturer_code,
            image_type,
            file_version,
            file_offset,
            maximum_data_size,
            page_size,
        })
    }
}

/// `buildImageBlockPayload`: `(fileOffset, data)` of the next block.
pub(super) fn block(
    image: &Image,
    req: &BlockRequest,
    page_offset: u32,
    page_size: u32,
    base_size: u8,
) -> (u32, Vec<u8>) {
    let mut size = u32::from(base_size);
    if matches!(
        req.manufacturer_code,
        manufacturer::INSTA | manufacturer::DRESDEN_ELEKTRONIK
    ) {
        // OTA only works with data sizes of 40 and smaller
        size = 40;
    }
    if req.manufacturer_code == manufacturer::LEGRAND {
        size = u32::from(req.maximum_data_size);
    }
    size = size.min(u32::from(req.maximum_data_size));
    let mut start = req.file_offset + page_offset;
    if req.manufacturer_code == manufacturer::LEGRAND
        && req.file_offset == 50
        && req.maximum_data_size == 12
    {
        // Koenkk/zigbee-OTA#328: resets the OTA stack of these devices
        tracing::info!("Detected Legrand firmware issue, attempting to reset the OTA stack");
        start = 78;
        size = 64;
    }
    if page_size > 0 {
        size = size.min(page_size - page_offset);
    }
    let len = u32::try_from(image.raw.len()).unwrap_or(u32::MAX);
    let start = start.min(len);
    let end = (start + size).min(len);
    (start, image.raw[start as usize..end as usize].to_vec())
}

pub(super) fn block_response(req: &BlockRequest, offset: u32, data: &[u8]) -> Vec<u8> {
    let mut p = vec![status::SUCCESS];
    p.extend_from_slice(&req.manufacturer_code.to_le_bytes());
    p.extend_from_slice(&req.image_type.to_le_bytes());
    p.extend_from_slice(&req.file_version.to_le_bytes());
    p.extend_from_slice(&offset.to_le_bytes());
    // blocks are at most the device's (u8) maximum data size, see `block`
    p.push(u8::try_from(data.len()).expect("block larger than 255 bytes"));
    p.extend_from_slice(data);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal valid OTA file: 56 byte header + one upgrade image sub-element.
    fn image_file(manufacturer: u16, image_type: u16, version: u32, data: &[u8]) -> Vec<u8> {
        let total = 56 + 6 + u32::try_from(data.len()).unwrap();
        let mut f = FILE_IDENTIFIER.to_vec();
        f.extend_from_slice(&0x0100u16.to_le_bytes()); // header version
        f.extend_from_slice(&56u16.to_le_bytes()); // header length
        f.extend_from_slice(&0u16.to_le_bytes()); // field control
        f.extend_from_slice(&manufacturer.to_le_bytes());
        f.extend_from_slice(&image_type.to_le_bytes());
        f.extend_from_slice(&version.to_le_bytes());
        f.extend_from_slice(&2u16.to_le_bytes()); // stack version
        f.extend_from_slice(&[0u8; 32]); // header string
        f.extend_from_slice(&total.to_le_bytes());
        f.extend_from_slice(&0u16.to_le_bytes()); // tag: upgrade image
        f.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
        f.extend_from_slice(data);
        f
    }

    #[test]
    fn parses_and_validates_images() {
        let data: Vec<u8> = (0..200u8).collect();
        let file = image_file(0x1286, 8199, 0x1009, &data);
        // a vendor prefix before the identifier is stripped
        let mut prefixed = vec![0xaa; 10];
        prefixed.extend_from_slice(&file);
        let sha = hex::encode(Sha512::digest(&prefixed));
        let image = parse_image(validate_firmware(&prefixed, Some(&sha)).unwrap()).unwrap();
        assert_eq!(
            (
                image.manufacturer_code,
                image.image_type,
                image.file_version,
                image.total_size
            ),
            (0x1286, 8199, 0x1009, 262)
        );
        assert_eq!(image.raw, file);
        assert!(validate_firmware(&prefixed, Some("00")).is_err());
        let mut truncated = file.clone();
        truncated.truncate(100);
        assert!(parse_image(&truncated).is_err());
        let mut bad_size = file;
        bad_size[52] = 10;
        assert!(parse_image(&bad_size).is_err());
    }

    #[test]
    fn image_blocks_follow_herdsman() {
        let data = vec![7u8; 300];
        let image = parse_image(&image_file(0x1286, 1, 2, &data)).unwrap();
        let req = BlockRequest {
            manufacturer_code: 0x1286,
            image_type: 1,
            file_version: 2,
            file_offset: 100,
            maximum_data_size: 64,
            page_size: 0,
        };
        let (offset, chunk) = block(&image, &req, 0, 0, 50);
        assert_eq!((offset, chunk.len()), (100, 50));
        // limited by the device's maximum data size
        let small = BlockRequest {
            maximum_data_size: 32,
            ..req
        };
        assert_eq!(block(&image, &small, 0, 0, 50).1.len(), 32);
        // Insta / dresden elektronik: 40 bytes
        let insta = BlockRequest {
            manufacturer_code: manufacturer::INSTA,
            ..req
        };
        assert_eq!(block(&image, &insta, 0, 0, 50).1.len(), 40);
        // end of file
        let last = BlockRequest {
            file_offset: 340,
            ..req
        };
        assert_eq!(
            block(&image, &last, 0, 0, 50),
            (340, image.raw[340..].to_vec())
        );
        // page requests: blocks within the page
        assert_eq!(block(&image, &req, 50, 70, 50).1.len(), 20);
        let rsp = block_response(&req, 100, &[1, 2, 3]);
        assert_eq!(
            rsp,
            [0, 0x86, 0x12, 1, 0, 2, 0, 0, 0, 100, 0, 0, 0, 3, 1, 2, 3]
        );
    }
}
