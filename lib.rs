use wasm_bindgen::prelude::*;

const Z: u8 = 0x80;
const N: u8 = 0x40;
const H: u8 = 0x20;
const C: u8 = 0x10;

fn fl(z: bool, n: bool, h: bool, c: bool) -> u8 {
    (if z { Z } else { 0 }) | (if n { N } else { 0 }) | (if h { H } else { 0 }) | (if c { C } else { 0 })
}

#[wasm_bindgen]
pub struct Gb {
    rom: Vec<u8>,
    vram: Vec<u8>,
    eram: Vec<u8>,
    wram: Vec<u8>,
    oam: Vec<u8>,
    io: Vec<u8>,
    hram: Vec<u8>,
    ie: u8,
    r: [u8; 8], // B C D E H L (HL) A
    f: u8,
    sp: u16,
    pc: u16,
    ime: bool,
    ei: u8,
    halted: bool,
    mbc: u8,
    bank: usize,
    rbank: usize,
    ram_en: bool,
    div: u16,
    tacc: u32,
    lc: u32,
    wly: u8,
    stat_line: bool,
    cyc: u32,
    fr: bool,
    joy: u8, // bit0..7: right left up down A B select start
    fb: Vec<u8>,
    ser: Vec<u8>,
}
