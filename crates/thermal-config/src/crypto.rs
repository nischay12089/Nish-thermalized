//! Pure-Rust AES-128-CBC decryptor for Xiaomi `/odm/etc/thermal-*.conf` and
//! `/vendor/etc/thermal-*.conf` encrypted profiles.
//!
//! Supports:
//! 1. Automatic plaintext detection (e.g. `thermal-in-chg-only.conf`, `thermald-devices.conf`).
//! 2. Xiaomi ODM/vendor standard key/IV (`b"thermalopenssl.h"` / `b"thermalopenssl.h"`).
//! 3. Xiaomi white-box unwrapped AES-128 key (`6bc1bee22e409f96e93d7e117393172a`).

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

const INV_SBOX: [u8; 256] = {
    let mut tbl = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        tbl[SBOX[i] as usize] = i as u8;
        i += 1;
    }
    tbl
};

const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];
const INV_SHIFT_ROWS: [usize; 16] = [0, 13, 10, 7, 4, 1, 14, 11, 8, 5, 2, 15, 12, 9, 6, 3];

pub const XIAOMI_DEFAULT_KEY: &[u8; 16] = b"thermalopenssl.h";
pub const XIAOMI_DEFAULT_IV: &[u8; 16] = b"thermalopenssl.h";
pub const XIAOMI_WHITEBOX_KEY: [u8; 16] = [
    0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96,
    0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93, 0x17, 0x2a,
];

#[inline]
fn xtime(a: u8) -> u8 {
    if (a & 0x80) != 0 {
        (a << 1) ^ 0x1b
    } else {
        a << 1
    }
}

#[inline]
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    p
}

fn expand_key_128(key: &[u8; 16]) -> [[u8; 16]; 11] {
    let mut w = [[0u8; 4]; 44];
    for i in 0..4 {
        w[i].copy_from_slice(&key[i * 4..(i + 1) * 4]);
    }
    for i in 4..44 {
        let mut temp = w[i - 1];
        if i % 4 == 0 {
            temp = [
                SBOX[temp[1] as usize] ^ RCON[i / 4],
                SBOX[temp[2] as usize],
                SBOX[temp[3] as usize],
                SBOX[temp[0] as usize],
            ];
        }
        for j in 0..4 {
            w[i][j] = w[i - 4][j] ^ temp[j];
        }
    }
    let mut rkeys = [[0u8; 16]; 11];
    for r in 0..11 {
        for c in 0..4 {
            rkeys[r][c * 4..(c + 1) * 4].copy_from_slice(&w[r * 4 + c]);
        }
    }
    rkeys
}

fn aes128_decrypt_block(blk: &[u8; 16], rkeys: &[[u8; 16]; 11]) -> [u8; 16] {
    let mut s = [0u8; 16];
    for i in 0..16 {
        s[i] = blk[i] ^ rkeys[10][i];
    }
    for r in (1..=9).rev() {
        let mut tmp = [0u8; 16];
        for i in 0..16 {
            tmp[i] = INV_SBOX[s[INV_SHIFT_ROWS[i]] as usize] ^ rkeys[r][i];
        }
        for c in 0..4 {
            let a0 = tmp[c * 4];
            let a1 = tmp[c * 4 + 1];
            let a2 = tmp[c * 4 + 2];
            let a3 = tmp[c * 4 + 3];
            s[c * 4] = gmul(a0, 14) ^ gmul(a1, 11) ^ gmul(a2, 13) ^ gmul(a3, 9);
            s[c * 4 + 1] = gmul(a0, 9) ^ gmul(a1, 14) ^ gmul(a2, 11) ^ gmul(a3, 13);
            s[c * 4 + 2] = gmul(a0, 13) ^ gmul(a1, 9) ^ gmul(a2, 14) ^ gmul(a3, 11);
            s[c * 4 + 3] = gmul(a0, 11) ^ gmul(a1, 13) ^ gmul(a2, 9) ^ gmul(a3, 14);
        }
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = INV_SBOX[s[INV_SHIFT_ROWS[i]] as usize] ^ rkeys[0][i];
    }
    out
}

pub fn aes128_cbc_decrypt(data: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Option<Vec<u8>> {
    if data.len() < 16 || data.len() % 16 != 0 {
        return None;
    }
    let rkeys = expand_key_128(key);
    let mut out = Vec::with_capacity(data.len());
    let mut prev = *iv;

    for chunk in data.chunks_exact(16) {
        let mut ct = [0u8; 16];
        ct.copy_from_slice(chunk);
        let pt = aes128_decrypt_block(&ct, &rkeys);
        for i in 0..16 {
            out.push(pt[i] ^ prev[i]);
        }
        prev = ct;
    }

    if let Some(&pad) = out.last() {
        let pad_len = pad as usize;
        if (1..=16).contains(&pad_len)
            && out.len() >= pad_len
            && out[out.len() - pad_len..].iter().all(|&b| b == pad)
        {
            out.truncate(out.len() - pad_len);
        }
    }
    // Strip trailing NUL padding if present
    while out.last() == Some(&0) {
        out.pop();
    }
    Some(out)
}

fn looks_like_plaintext_config(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let sample_len = bytes.len().min(128);
    let ascii_ok = bytes[..sample_len]
        .iter()
        .all(|&b| matches!(b, b'\t' | b'\r' | b'\n' | 0x20..=0x7e));
    if !ascii_ok {
        return false;
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        let trimmed = s.trim_start();
        trimmed.starts_with('[')
            || trimmed.starts_with('#')
            || trimmed.starts_with("<?xml")
            || trimmed.contains("algo_type")
            || trimmed.contains(".conf")
    } else {
        false
    }
}

/// Transparently decodes either a plaintext or Xiaomi AES-128-CBC encrypted
/// thermal configuration buffer into UTF-8 text.
pub fn decode_thermal_config_bytes(raw: &[u8]) -> Result<String, String> {
    if looks_like_plaintext_config(raw) {
        return String::from_utf8(raw.to_vec())
            .map_err(|e| format!("invalid UTF-8 in plaintext config: {e}"));
    }

    let candidates: &[(&[u8; 16], &[u8; 16])] = &[
        (XIAOMI_DEFAULT_KEY, XIAOMI_DEFAULT_IV),
        (&XIAOMI_WHITEBOX_KEY, XIAOMI_DEFAULT_IV),
        (&XIAOMI_WHITEBOX_KEY, &XIAOMI_WHITEBOX_KEY),
    ];

    for (key, iv) in candidates {
        if let Some(pt) = aes128_cbc_decrypt(raw, key, iv) {
            if looks_like_plaintext_config(&pt) {
                return String::from_utf8(pt)
                    .map_err(|e| format!("decrypted config invalid UTF-8: {e}"));
            }
        }
    }

    Err(format!(
        "unable to decode or decrypt thermal config ({} bytes)",
        raw.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_plaintext_directly() {
        let plain = b"[INDIA-SS-CPU0]\nalgo_type\tss\nsensor\tVIRTUAL-SENSOR0\n";
        let out = decode_thermal_config_bytes(plain).expect("plaintext decode");
        assert!(out.contains("[INDIA-SS-CPU0]"));
    }
}
