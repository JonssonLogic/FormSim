//! CRC-32 as in zlib, gzip and PNG (ISO-HDLC): the reflected polynomial 0xEDB88320, initial
//! value 0xFFFFFFFF and final XOR 0xFFFFFFFF, whose check value for the ASCII text
//! "123456789" is 0xCBF43926.
//!
//! Slicing by 8, Kounavis and Berry's table method, processes eight bytes per step with eight
//! tables of 256 entries, built at compile time.

/// The reflected generator polynomial of CRC-32.
const POLYNOMIAL: u32 = 0xEDB8_8320;

/// `TABLES[0][b]` is the CRC of the byte b alone; `TABLES[k][b]` that of b followed by k zero
/// bytes.
static TABLES: [[u32; 256]; 8] = tables();

const fn tables() -> [[u32; 256]; 8] {
    let mut tables = [[0_u32; 256]; 8];
    let mut byte = 0;
    while byte < 256 {
        let mut crc = byte as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ POLYNOMIAL
            } else {
                crc >> 1
            };
            bit += 1;
        }
        tables[0][byte] = crc;
        byte += 1;
    }
    let mut byte = 0;
    while byte < 256 {
        let mut k = 1;
        while k < 8 {
            let previous = tables[k - 1][byte];
            tables[k][byte] = (previous >> 8) ^ tables[0][(previous & 0xFF) as usize];
            k += 1;
        }
        byte += 1;
    }
    tables
}

/// The CRC-32 of `bytes`.
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    let (blocks, rest) = bytes.as_chunks::<8>();
    for block in blocks {
        let low = u32::from_le_bytes([block[0], block[1], block[2], block[3]]) ^ crc;
        let high = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
        crc = TABLES[7][(low & 0xFF) as usize]
            ^ TABLES[6][((low >> 8) & 0xFF) as usize]
            ^ TABLES[5][((low >> 16) & 0xFF) as usize]
            ^ TABLES[4][(low >> 24) as usize]
            ^ TABLES[3][(high & 0xFF) as usize]
            ^ TABLES[2][((high >> 8) & 0xFF) as usize]
            ^ TABLES[1][((high >> 16) & 0xFF) as usize]
            ^ TABLES[0][(high >> 24) as usize];
    }
    for &byte in rest {
        crc = TABLES[0][((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::crc32;

    /// CRC-32 one bit at a time, straight from the definition.
    fn bitwise(bytes: &[u8]) -> u32 {
        let mut crc = !0_u32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    #[test]
    fn the_check_value_of_crc_32_is_cbf43926() {
        // The catalogue's check value for CRC-32/ISO-HDLC, the CRC of zlib, gzip and PNG.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn slicing_by_8_agrees_with_the_bitwise_crc_for_every_length_and_offset() {
        // Lengths 0 to 40 cover every remainder of the 8-byte blocks; the offsets shift the
        // blocks against the data.
        let data: Vec<u8> = (0_u32..48).map(|i| (i * 37 + 11) as u8).collect();
        for start in 0..8 {
            for len in 0..=40 {
                let bytes = &data[start..start + len];
                assert_eq!(crc32(bytes), bitwise(bytes), "start {start}, length {len}");
            }
        }
    }

    #[test]
    fn a_flipped_bit_changes_the_crc() {
        let mut data = *b"FormSim results, version 0";
        let crc = crc32(&data);
        for bit in 0..data.len() * 8 {
            data[bit / 8] ^= 1 << (bit % 8);
            assert_ne!(crc32(&data), crc, "bit {bit}");
            data[bit / 8] ^= 1 << (bit % 8);
        }
    }
}
