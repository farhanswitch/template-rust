use rand::RngCore;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum UuidError {}

impl std::fmt::Display for UuidError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "UUID error")
    }
}

impl std::error::Error for UuidError {}

pub fn generate_uuid_v7() -> Result<String, UuidError> {
    let mut uuid = [0u8; 16];

    // Get timestamp in milliseconds
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;

    // Put timestamp in first 6 bytes (48 bits)
    let timestamp_high = (timestamp >> 16) as u32;
    let timestamp_low = (timestamp & 0xFFFF) as u16;

    uuid[0..4].copy_from_slice(&timestamp_high.to_be_bytes());
    uuid[4..6].copy_from_slice(&timestamp_low.to_be_bytes());

    // Generate random bytes for the remaining parts
    let mut rng = rand::rng();
    rng.fill_bytes(&mut uuid[6..]);

    // Set version 7 (0111) in bits 48-51
    uuid[6] = 0x70 | (uuid[6] & 0x0F);

    // Set variant 2 (10) in bits 64-65
    uuid[8] = 0x80 | (uuid[8] & 0x3F);

    // Format UUID string with hyphens
    Ok(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        uuid[0],
        uuid[1],
        uuid[2],
        uuid[3],
        uuid[4],
        uuid[5],
        uuid[6],
        uuid[7],
        uuid[8],
        uuid[9],
        uuid[10],
        uuid[11],
        uuid[12],
        uuid[13],
        uuid[14],
        uuid[15]
    ))
}
