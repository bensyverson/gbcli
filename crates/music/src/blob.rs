//! A song as the bytes hUGEDriver reads, for a player with no assembler: the
//! layout [`crate::rgbds_asm`] writes (the same sections in the same order,
//! the same optimizations), with every pointer made an offset from the
//! blob's first byte instead of a linked address. The first byte is the
//! descriptor, so a pointer of 0 still means "none" (a subpattern an
//! instrument lacks).
//!
//! A driver that reads past a table (an instrument or wave number above the
//! highest the export counted) therefore finds the same bytes the ROM's
//! driver does, except where it reads a pointer: those hold offsets here.
//! A routine is assembly text in the song and machine code in the ROM, so
//! the blob holds the text's bytes and the `ret` the asm adds: the layout is
//! the ROM's when every routine is empty (one `ret` each), and a reader that
//! cannot run Z80 code finds a non-empty routine by its length in the routines
//! table, which is all a reader needs to refuse the song.

use std::collections::HashMap;

use crate::asm::{Used, bank, instrument_bytes, optimize, slot_number};
use crate::model::{Bank, Cell, NO_NOTE, PLAYED_SUBPATTERN_ROWS, Song};
use crate::notes::note_name;

/// A `dw` to a label, written once every label has an offset.
struct Fixup {
    at: usize,
    label: String,
}

#[derive(Default)]
struct Blob {
    bytes: Vec<u8>,
    labels: HashMap<String, usize>,
    fixups: Vec<Fixup>,
}

impl Blob {
    fn label(&mut self, name: impl Into<String>) {
        self.labels.insert(name.into(), self.bytes.len());
    }

    fn db(&mut self, byte: u8) {
        self.bytes.push(byte);
    }

    fn dw_label(&mut self, label: impl Into<String>) {
        self.fixups.push(Fixup {
            at: self.bytes.len(),
            label: label.into(),
        });
        self.bytes.extend_from_slice(&[0, 0]);
    }

    fn dw_zero(&mut self) {
        self.bytes.extend_from_slice(&[0, 0]);
    }

    /// hUGE.inc's `dn`: the note with instrument bit 4 above it, then the
    /// instrument's low nibble over the effect's high nibble, then the
    /// effect's low byte.
    fn dn(&mut self, note: u8, instrument: i32, effect: i32) {
        let instrument = instrument as u32;
        self.db(note | (((instrument & 0x10) << 3) as u8));
        self.db((((instrument << 4) & 0xFF) | ((effect as u32) >> 8)) as u8);
        self.db((effect & 0xFF) as u8);
    }

    fn finish(mut self) -> Vec<u8> {
        for f in &self.fixups {
            let to = self.labels[&f.label] as u16;
            self.bytes[f.at..f.at + 2].copy_from_slice(&to.to_le_bytes());
        }
        self.bytes
    }
}

fn effect(c: &Cell) -> i32 {
    ((c.effect_code << 8) | i32::from(c.effect_param)) & 0xFFF
}

/// The song as the packed blob hUGEDriver plays from: see the module docs.
/// Each routine's text bytes are followed by the `ret` the asm adds.
pub fn rgbds_blob(song: &Song) -> Vec<u8> {
    let mut song = song.clone();
    song.normalize();
    optimize(&mut song);
    let used = Used::of(&song);
    let mut b = Blob::default();

    b.label("descriptor");
    b.db(song.ticks_per_row as u8);
    b.dw_label("order_cnt");
    for n in 1..=4 {
        b.dw_label(format!("order{n}"));
    }
    for l in ["duty_instruments", "wave_instruments", "noise_instruments"] {
        b.dw_label(l);
    }
    b.dw_label("routines");
    b.dw_label("waves");

    b.label("order_cnt");
    b.db((song.orders[0].len() * 2) as u8);
    for (c, order) in song.orders.iter().enumerate() {
        b.label(format!("order{}", c + 1));
        for k in order {
            b.dw_label(format!("P{k}"));
        }
    }

    for p in song
        .patterns
        .iter()
        .filter(|p| used.patterns.contains(&p.key))
    {
        b.label(format!("P{}", p.key));
        for c in &p.rows {
            let note = if note_name(c.note).is_some() {
                c.note as u8
            } else {
                NO_NOTE as u8
            };
            let instrument = if (0..=15).contains(&c.instrument) {
                c.instrument
            } else {
                0
            };
            b.dn(note, instrument, effect(c));
        }
    }

    for (i, ins) in song.instruments.iter().enumerate() {
        let n = slot_number(i);
        if ins.subpattern_enabled != 0 && used.instrument(n, bank(ins, i)) {
            b.label(format!("SP{}_{n}", bank(ins, i) as usize));
            for (row, c) in ins.subpattern[..PLAYED_SUBPATTERN_ROWS].iter().enumerate() {
                let note = if c.note == NO_NOTE { NO_NOTE } else { c.note };
                let jump = if row == PLAYED_SUBPATTERN_ROWS - 1 && c.volume == 0 {
                    1
                } else {
                    c.volume.clamp(0, 32)
                };
                b.dn(note as u8, jump, effect(c));
            }
        }
    }

    for (label, bk) in [
        ("duty_instruments", Bank::Square),
        ("wave_instruments", Bank::Wave),
        ("noise_instruments", Bank::Noise),
    ] {
        b.label(label);
        let start = bk as usize * crate::model::BANK_SIZE;
        for n in 1..=used.highest(bk).max(0) {
            let slot = start + n as usize - 1;
            let ins = &song.instruments[slot];
            let kind = bank(ins, slot);
            let bytes = instrument_bytes(ins, kind);
            let table = |b: &mut Blob| {
                if ins.subpattern_enabled != 0 {
                    b.dw_label(format!("SP{}_{n}", kind as usize));
                } else {
                    b.dw_zero();
                }
            };
            if kind == Bank::Noise {
                let mut mask = bytes[0];
                if ins.length_enabled != 0 {
                    mask |= 0x40;
                }
                if ins.counter_step == 1 {
                    mask |= 0x80;
                }
                b.db(bytes[1]);
                table(&mut b);
                b.db(mask);
                b.db(0);
                b.db(0);
            } else {
                b.db(bytes[0]);
                b.db(bytes[1]);
                b.db(bytes[2]);
                table(&mut b);
                b.db(bytes[3]);
            }
        }
    }

    for (i, routine) in song.routines.iter().enumerate() {
        b.label(format!("R{i}"));
        b.bytes.extend_from_slice(routine);
        b.db(0xC9);
    }
    b.label("routines");
    for i in 0..song.routines.len() {
        b.dw_label(format!("R{i}"));
    }

    b.label("waves");
    for (i, wave) in song.waves.iter().enumerate() {
        if i as i64 > used.highest_wave {
            break;
        }
        for p in wave.chunks(2) {
            b.db(((u32::from(p[0]) << 4) | u32::from(p[1])) as u8);
        }
    }
    b.finish()
}
