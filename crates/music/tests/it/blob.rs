//! The packed blob: `rgbds_asm`'s layout with every pointer an offset from
//! the blob's first byte (blob.rs). That a driver plays it like the ROM's
//! is checked on the loadhigh side, by a port held to the ROM's register
//! writes; here the layout is checked against what the asm says.

use gbcli_music::{
    BLANK_ROWS, Cell, EXAMPLE, NO_NOTE, Pattern, ROUTINES, Song, parse_text, rgbds_asm, rgbds_blob,
};

fn word(b: &[u8], at: usize) -> usize {
    usize::from(b[at]) | (usize::from(b[at + 1]) << 8)
}

fn song(keys: [i32; 4]) -> Song {
    let mut s = Song::default();
    for key in keys {
        if s.pattern(key).is_none() {
            s.patterns.push(Pattern {
                key,
                rows: BLANK_ROWS,
            });
        }
    }
    s.orders = keys.map(|k| vec![k]);
    s
}

#[test]
fn the_descriptor_is_the_speed_then_ten_offsets_into_the_blob() {
    let mut s = song([0, 1, 2, 3]);
    s.ticks_per_row = 6;
    let b = rgbds_blob(&s);
    assert_eq!(b[0], 6);
    // order_cnt follows the 21-byte descriptor, and holds two per order.
    assert_eq!(word(&b, 1), 21);
    assert_eq!(b[21], 2);
    for i in 0..10 {
        let at = word(&b, 1 + 2 * i);
        assert!(at <= b.len(), "pointer {i} is {at}, past {} bytes", b.len());
    }
}

#[test]
fn orders_point_at_patterns_of_64_cells_of_three_bytes() {
    let mut s = song([0, 1, 2, 3]);
    s.patterns[0].rows[0] = Cell {
        note: 24,
        instrument: 1,
        effect_code: 0xC,
        effect_param: 0x0F,
        ..Cell::BLANK
    };
    s.patterns[0].rows[1] = Cell {
        note: 13,
        instrument: 16,
        effect_code: 4,
        effect_param: 0x21,
        ..Cell::BLANK
    };
    let b = rgbds_blob(&s);
    let order1 = word(&b, 3);
    let p0 = word(&b, order1);
    // dn C-5,1,$C0F then dn C#4,0,$421 (instrument 16 stores as 0).
    assert_eq!(b[p0..p0 + 3], [24, 0x1C, 0x0F]);
    assert_eq!(b[p0 + 3..p0 + 6], [13, 0x04, 0x21]);
    assert_eq!(b[p0 + 6], NO_NOTE as u8);
    // Four distinct blank-or-not patterns: the blank ones are stored once.
    let order2 = word(&b, 5);
    assert_eq!(word(&b, order2), word(&b, word(&b, 7)));
    assert_eq!(word(&b, order2), p0 + 64 * 3);
}

#[test]
fn an_empty_routine_is_one_ret_and_the_table_lists_sixteen() {
    let b = rgbds_blob(&song([0, 1, 2, 3]));
    let table = word(&b, 17);
    let waves = word(&b, 19);
    assert_eq!(waves - table, 2 * ROUTINES);
    for i in 0..ROUTINES {
        let at = word(&b, table + 2 * i);
        assert_eq!(b[at], 0xC9, "routine {i}");
        // Routines are packed back to back, one byte each.
        assert_eq!(at, table - ROUTINES + i);
    }
}

#[test]
fn a_routine_with_text_is_longer_than_one_byte() {
    let mut s = song([0, 1, 2, 3]);
    s.routines[3] = b"ld a, 1".to_vec();
    let b = rgbds_blob(&s);
    let table = word(&b, 17);
    let len = word(&b, table + 2 * 4) - word(&b, table + 2 * 3);
    assert_eq!(len, 8);
}

#[test]
fn the_example_blob_has_the_asms_size_in_bytes_of_data() {
    // Every `dn` line is 3 bytes: the asm's count of them is the blob's
    // patterns' share.
    let s = parse_text(EXAMPLE).unwrap();
    let asm = String::from_utf8(rgbds_asm(&s, "song_e")).unwrap();
    let cells = asm.lines().filter(|l| l.starts_with(" dn ")).count();
    let b = rgbds_blob(&s);
    assert!(b.len() > cells * 3);
    let order1 = word(&b, 3);
    let p = word(&b, order1);
    assert!(p + 64 * 3 <= b.len());
}
