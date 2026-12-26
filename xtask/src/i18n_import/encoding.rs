//! Decoding of the legacy single-byte encodings used by `tcl/lang/*.tcl`.
//!
//! `xtask` depends on the standard library only, so the three non-UTF-8
//! encodings Scid vs PC uses are decoded here with embedded tables instead of
//! pulling in `encoding_rs`. Each table maps the high half (`0x80..=0xFF`) of
//! the byte range to a `char`; the low half is ASCII and maps to itself.
//!
//! The encoding of each catalog is declared by Scid itself in
//! `tcl/language.tcl` (`langTable`) and `tcl/lang/langList.tcl` (`encodings`).

/// A text encoding a Scid language catalog can be stored in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// UTF-8.
    Utf8,
    /// ISO-8859-1 (Latin-1): western Europe.
    Iso8859_1,
    /// ISO-8859-2 (Latin-2): central Europe.
    Iso8859_2,
    /// Windows-1250: central Europe, with the C1 range in use.
    Cp1250,
}

impl Encoding {
    /// The name Scid writes in `langTable`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Encoding::Utf8 => "utf-8",
            Encoding::Iso8859_1 => "iso8859-1",
            Encoding::Iso8859_2 => "iso8859-2",
            Encoding::Cp1250 => "cp1250",
        }
    }
}

/// Decodes `bytes` as `encoding`, replacing anything undefined or malformed
/// with `U+FFFD`. External input must never make the tool fail, so this
/// function cannot return an error.
pub(crate) fn decode(bytes: &[u8], encoding: Encoding) -> String {
    match encoding {
        Encoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        Encoding::Iso8859_1 => bytes.iter().map(|&b| char::from(b)).collect(),
        Encoding::Iso8859_2 => decode_table(bytes, &ISO8859_2_HIGH),
        Encoding::Cp1250 => decode_table(bytes, &CP1250_HIGH),
    }
}

fn decode_table(bytes: &[u8], high: &[char; 128]) -> String {
    bytes
        .iter()
        .map(|&b| match usize::from(b).checked_sub(0x80) {
            // The index is 0..=127 by construction, but `get` keeps the
            // function free of panics even if the table ever shrinks.
            Some(index) => high
                .get(index)
                .copied()
                .unwrap_or(char::REPLACEMENT_CHARACTER),
            None => char::from(b),
        })
        .collect()
}

/// `0x80..=0xFF` of ISO-8859-2.
const ISO8859_2_HIGH: [char; 128] = [
    '\u{0080}', '\u{0081}', '\u{0082}', '\u{0083}', '\u{0084}', '\u{0085}', '\u{0086}', '\u{0087}',
    '\u{0088}', '\u{0089}', '\u{008a}', '\u{008b}', '\u{008c}', '\u{008d}', '\u{008e}', '\u{008f}',
    '\u{0090}', '\u{0091}', '\u{0092}', '\u{0093}', '\u{0094}', '\u{0095}', '\u{0096}', '\u{0097}',
    '\u{0098}', '\u{0099}', '\u{009a}', '\u{009b}', '\u{009c}', '\u{009d}', '\u{009e}', '\u{009f}',
    '\u{00a0}', '\u{0104}', '\u{02d8}', '\u{0141}', '\u{00a4}', '\u{013d}', '\u{015a}', '\u{00a7}',
    '\u{00a8}', '\u{0160}', '\u{015e}', '\u{0164}', '\u{0179}', '\u{00ad}', '\u{017d}', '\u{017b}',
    '\u{00b0}', '\u{0105}', '\u{02db}', '\u{0142}', '\u{00b4}', '\u{013e}', '\u{015b}', '\u{02c7}',
    '\u{00b8}', '\u{0161}', '\u{015f}', '\u{0165}', '\u{017a}', '\u{02dd}', '\u{017e}', '\u{017c}',
    '\u{0154}', '\u{00c1}', '\u{00c2}', '\u{0102}', '\u{00c4}', '\u{0139}', '\u{0106}', '\u{00c7}',
    '\u{010c}', '\u{00c9}', '\u{0118}', '\u{00cb}', '\u{011a}', '\u{00cd}', '\u{00ce}', '\u{010e}',
    '\u{0110}', '\u{0143}', '\u{0147}', '\u{00d3}', '\u{00d4}', '\u{0150}', '\u{00d6}', '\u{00d7}',
    '\u{0158}', '\u{016e}', '\u{00da}', '\u{0170}', '\u{00dc}', '\u{00dd}', '\u{0162}', '\u{00df}',
    '\u{0155}', '\u{00e1}', '\u{00e2}', '\u{0103}', '\u{00e4}', '\u{013a}', '\u{0107}', '\u{00e7}',
    '\u{010d}', '\u{00e9}', '\u{0119}', '\u{00eb}', '\u{011b}', '\u{00ed}', '\u{00ee}', '\u{010f}',
    '\u{0111}', '\u{0144}', '\u{0148}', '\u{00f3}', '\u{00f4}', '\u{0151}', '\u{00f6}', '\u{00f7}',
    '\u{0159}', '\u{016f}', '\u{00fa}', '\u{0171}', '\u{00fc}', '\u{00fd}', '\u{0163}', '\u{02d9}',
];

/// `0x80..=0xFF` of Windows-1250. The five unassigned positions
/// (`0x81`, `0x83`, `0x88`, `0x90`, `0x98`) decode to `U+FFFD`.
const CP1250_HIGH: [char; 128] = [
    '\u{20ac}', '\u{fffd}', '\u{201a}', '\u{fffd}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{fffd}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{015a}', '\u{0164}', '\u{017d}', '\u{0179}',
    '\u{fffd}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{fffd}', '\u{2122}', '\u{0161}', '\u{203a}', '\u{015b}', '\u{0165}', '\u{017e}', '\u{017a}',
    '\u{00a0}', '\u{02c7}', '\u{02d8}', '\u{0141}', '\u{00a4}', '\u{0104}', '\u{00a6}', '\u{00a7}',
    '\u{00a8}', '\u{00a9}', '\u{015e}', '\u{00ab}', '\u{00ac}', '\u{00ad}', '\u{00ae}', '\u{017b}',
    '\u{00b0}', '\u{00b1}', '\u{02db}', '\u{0142}', '\u{00b4}', '\u{00b5}', '\u{00b6}', '\u{00b7}',
    '\u{00b8}', '\u{0105}', '\u{015f}', '\u{00bb}', '\u{013d}', '\u{02dd}', '\u{013e}', '\u{017c}',
    '\u{0154}', '\u{00c1}', '\u{00c2}', '\u{0102}', '\u{00c4}', '\u{0139}', '\u{0106}', '\u{00c7}',
    '\u{010c}', '\u{00c9}', '\u{0118}', '\u{00cb}', '\u{011a}', '\u{00cd}', '\u{00ce}', '\u{010e}',
    '\u{0110}', '\u{0143}', '\u{0147}', '\u{00d3}', '\u{00d4}', '\u{0150}', '\u{00d6}', '\u{00d7}',
    '\u{0158}', '\u{016e}', '\u{00da}', '\u{0170}', '\u{00dc}', '\u{00dd}', '\u{0162}', '\u{00df}',
    '\u{0155}', '\u{00e1}', '\u{00e2}', '\u{0103}', '\u{00e4}', '\u{013a}', '\u{0107}', '\u{00e7}',
    '\u{010d}', '\u{00e9}', '\u{0119}', '\u{00eb}', '\u{011b}', '\u{00ed}', '\u{00ee}', '\u{010f}',
    '\u{0111}', '\u{0144}', '\u{0148}', '\u{00f3}', '\u{00f4}', '\u{0151}', '\u{00f6}', '\u{00f7}',
    '\u{0159}', '\u{016f}', '\u{00fa}', '\u{0171}', '\u{00fc}', '\u{00fd}', '\u{0163}', '\u{02d9}',
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_is_the_same_in_every_encoding() {
        let ascii = b"menuText E File \"File\" 0";
        for encoding in [
            Encoding::Utf8,
            Encoding::Iso8859_1,
            Encoding::Iso8859_2,
            Encoding::Cp1250,
        ] {
            assert_eq!(decode(ascii, encoding), "menuText E File \"File\" 0");
        }
    }

    #[test]
    fn decodes_latin1_accents() {
        // "Hervorhebung" with an umlaut, as `deutsch.tcl` once stored it.
        assert_eq!(decode(&[0x41, 0xE4, 0x5A], Encoding::Iso8859_1), "AäZ");
    }

    #[test]
    fn decodes_latin2_czech_letters() {
        // `czech.tcl`: "Nový" and "Otevřít" use these bytes.
        assert_eq!(decode(&[0xFD], Encoding::Iso8859_2), "ý");
        assert_eq!(decode(&[0xF8], Encoding::Iso8859_2), "ř");
        assert_eq!(decode(&[0xE8], Encoding::Iso8859_2), "č");
    }

    #[test]
    fn decodes_cp1250_c1_letters_that_latin2_lacks() {
        // `serbian.tcl` stores "Rančić" with bytes in the C1 range, which is
        // what tells Windows-1250 apart from ISO-8859-2.
        assert_eq!(decode(&[0x8A], Encoding::Cp1250), "Š");
        assert_eq!(decode(&[0x9A], Encoding::Cp1250), "š");
        assert_eq!(decode(&[0x9E], Encoding::Cp1250), "ž");
        assert_eq!(decode(&[0x8A], Encoding::Iso8859_2), "\u{8a}");
    }

    #[test]
    fn unassigned_and_malformed_bytes_become_the_replacement_char() {
        assert_eq!(decode(&[0x81], Encoding::Cp1250), "\u{fffd}");
        assert_eq!(decode(&[0xFF, 0xFE], Encoding::Utf8), "\u{fffd}\u{fffd}");
    }

    #[test]
    fn every_encoding_has_a_name() {
        assert_eq!(Encoding::Cp1250.name(), "cp1250");
        assert_eq!(Encoding::Utf8.name(), "utf-8");
    }
}
