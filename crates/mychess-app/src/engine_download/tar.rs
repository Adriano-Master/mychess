//! Reading one member out of a `.tar.gz` without extracting the rest.
//!
//! Only what the download needs: find a regular file by its exact name, copy
//! it to a **new** file chosen by the caller (the name inside the archive is
//! never used as a path), count and hash the bytes. Everything is capped.

use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::Path;

use flate2::read::GzDecoder;
use mychess_online::download::Sha256;

const BLOCK: usize = 512;

/// Why a member could not be taken out.
#[derive(Debug)]
pub(super) enum TarError {
    /// The archive is not a readable tar, or the member is bigger than allowed.
    Corrupt,
    /// There is no such regular file in it.
    NotFound,
    /// The user stopped it.
    Cancelled,
    /// Reading or writing failed.
    Io(io::ErrorKind),
}

impl From<io::Error> for TarError {
    fn from(e: io::Error) -> TarError {
        // A damaged gzip stream surfaces as InvalidInput/InvalidData/Unexpected EOF.
        match e.kind() {
            io::ErrorKind::InvalidData
            | io::ErrorKind::UnexpectedEof
            | io::ErrorKind::InvalidInput => TarError::Corrupt,
            kind => TarError::Io(kind),
        }
    }
}

fn octal(field: &[u8]) -> Option<u64> {
    let text: Vec<u8> = field
        .iter()
        .copied()
        .skip_while(|b| *b == b' ')
        .take_while(|b| (b'0'..=b'7').contains(b))
        .collect();
    if text.is_empty() {
        return field.iter().all(|b| matches!(b, 0 | b' ')).then_some(0);
    }
    text.iter().try_fold(0u64, |acc, b| {
        acc.checked_mul(8)?.checked_add(u64::from(b - b'0'))
    })
}

fn cstr(field: &[u8]) -> &[u8] {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    &field[..end]
}

fn checksum_ok(header: &[u8; BLOCK]) -> bool {
    let stored = octal(&header[148..156]);
    let sum: u64 = header
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if (148..156).contains(&i) {
                32
            } else {
                u64::from(*b)
            }
        })
        .sum();
    stored == Some(sum)
}

fn skip(reader: &mut impl Read, mut bytes: u64) -> Result<(), TarError> {
    let mut buf = vec![0u8; 64 * 1024];
    while bytes > 0 {
        let want = usize::try_from(bytes.min(buf.len() as u64)).unwrap_or(buf.len());
        let n = reader.read(&mut buf[..want])?;
        if n == 0 {
            return Err(TarError::Corrupt);
        }
        bytes -= n as u64;
    }
    Ok(())
}

/// Copies the regular file `member` of the archive to the new file `dest`,
/// at most `max_size` bytes. Returns its size and SHA-256. On any error the
/// partial `dest` is deleted (but a `dest` that already existed is left
/// alone and reported as an I/O error).
pub(super) fn extract_member(
    archive: &Path,
    member: &str,
    dest: &Path,
    max_size: u64,
    cancelled: &dyn Fn() -> bool,
) -> Result<(u64, String), TarError> {
    let mut reader = GzDecoder::new(BufReader::new(File::open(archive)?));
    loop {
        if cancelled() {
            return Err(TarError::Cancelled);
        }
        let mut header = [0u8; BLOCK];
        reader.read_exact(&mut header)?;
        if header.iter().all(|b| *b == 0) {
            return Err(TarError::NotFound);
        }
        if !checksum_ok(&header) {
            return Err(TarError::Corrupt);
        }
        let size = octal(&header[124..136]).ok_or(TarError::Corrupt)?;
        let padded = size.div_ceil(BLOCK as u64) * BLOCK as u64;
        let mut name = cstr(&header[..100]).to_vec();
        if &header[257..262] == b"ustar" && header[345] != 0 {
            let mut full = cstr(&header[345..500]).to_vec();
            full.push(b'/');
            full.extend_from_slice(&name);
            name = full;
        }
        let regular = matches!(header[156], b'0' | 0);
        if regular && name == member.as_bytes() {
            if size > max_size {
                return Err(TarError::Corrupt);
            }
            let out = OpenOptions::new().write(true).create_new(true).open(dest)?;
            let result = copy_exact(&mut reader, out, size, cancelled);
            return match result {
                Ok(hash) => {
                    skip(&mut reader, padded - size).ok();
                    Ok((size, hash))
                }
                Err(e) => {
                    drop(std::fs::remove_file(dest));
                    Err(e)
                }
            };
        }
        skip(&mut reader, padded)?;
    }
}

fn copy_exact(
    reader: &mut impl Read,
    mut out: File,
    size: u64,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, TarError> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut left = size;
    while left > 0 {
        if cancelled() {
            return Err(TarError::Cancelled);
        }
        let want = usize::try_from(left.min(buf.len() as u64)).unwrap_or(buf.len());
        let n = reader.read(&mut buf[..want])?;
        if n == 0 {
            return Err(TarError::Corrupt);
        }
        hasher.update(&buf[..n]);
        out.write_all(&buf[..n])?;
        left -= n as u64;
    }
    out.flush()?;
    Ok(hasher.finish_hex())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A `.tar.gz` of `(name, bytes)` regular files, written by hand.
    pub(crate) fn make_archive(path: &Path, files: &[(&str, &[u8])]) {
        let mut tar: Vec<u8> = Vec::new();
        for (name, data) in files {
            let mut h = [0u8; BLOCK];
            h[..name.len()].copy_from_slice(name.as_bytes());
            h[100..107].copy_from_slice(b"0000644");
            h[108..115].copy_from_slice(b"0000000");
            h[116..123].copy_from_slice(b"0000000");
            h[124..135].copy_from_slice(format!("{:011o}", data.len()).as_bytes());
            h[136..147].copy_from_slice(b"00000000000");
            h[156] = b'0';
            h[257..263].copy_from_slice(b"ustar\0");
            h[148..156].copy_from_slice(b"        ");
            let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
            h[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
            tar.extend_from_slice(&h);
            tar.extend_from_slice(data);
            tar.resize(tar.len().div_ceil(BLOCK) * BLOCK, 0);
        }
        tar.extend_from_slice(&[0u8; 2 * BLOCK]);
        let file = File::create(path).expect("create");
        let mut gz = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
        gz.write_all(&tar).expect("write");
        gz.finish().expect("finish");
    }

    fn hex(data: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(data);
        h.finish_hex()
    }

    #[test]
    fn takes_one_member_and_hashes_it() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let archive = tmp.path().join("a.tar.gz");
        let big = vec![9u8; 1300];
        make_archive(
            &archive,
            &[("d/readme", b"hello"), ("d/prog", &big), ("d/last", b"z")],
        );
        let dest = tmp.path().join("out");
        let (size, hash) =
            extract_member(&archive, "d/prog", &dest, 10_000, &|| false).expect("extract");
        assert_eq!(size, 1300);
        assert_eq!(hash, hex(&big));
        assert_eq!(std::fs::read(&dest).expect("read"), big);
    }

    #[test]
    fn a_missing_member_a_too_big_one_and_a_cancel_leave_no_file() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let archive = tmp.path().join("a.tar.gz");
        make_archive(&archive, &[("d/prog", &[1u8; 600])]);
        let dest = tmp.path().join("out");
        assert!(matches!(
            extract_member(&archive, "d/none", &dest, 10_000, &|| false),
            Err(TarError::NotFound)
        ));
        assert!(matches!(
            extract_member(&archive, "d/prog", &dest, 100, &|| false),
            Err(TarError::Corrupt)
        ));
        assert!(matches!(
            extract_member(&archive, "d/prog", &dest, 10_000, &|| true),
            Err(TarError::Cancelled)
        ));
        assert!(!dest.exists());
    }

    #[test]
    fn garbage_and_truncated_archives_are_errors_not_panics() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("out");
        let junk = tmp.path().join("junk");
        std::fs::write(&junk, b"this is not gzip at all").expect("write");
        assert!(extract_member(&junk, "x", &dest, 10, &|| false).is_err());
        let archive = tmp.path().join("a.tar.gz");
        make_archive(&archive, &[("d/prog", &[1u8; 5000])]);
        let bytes = std::fs::read(&archive).expect("read");
        std::fs::write(&archive, &bytes[..bytes.len() / 2]).expect("write");
        assert!(extract_member(&archive, "d/prog", &dest, 10_000, &|| false).is_err());
        assert!(!dest.exists());
    }

    #[test]
    fn an_existing_destination_is_not_touched() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let archive = tmp.path().join("a.tar.gz");
        make_archive(&archive, &[("d/prog", b"new")]);
        let dest = tmp.path().join("out");
        std::fs::write(&dest, b"mine").expect("write");
        assert!(extract_member(&archive, "d/prog", &dest, 10, &|| false).is_err());
        assert_eq!(std::fs::read(&dest).expect("read"), b"mine");
    }

    #[test]
    fn octal_fields() {
        assert_eq!(octal(b"00000001750\0"), Some(0o1750));
        assert_eq!(octal(b"         \0"), Some(0));
        assert_eq!(octal(b"zzz"), None);
    }
}
