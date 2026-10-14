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

#[wasm_bindgen]
impl Gb {
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Gb {
        let t = rom.get(0x147).copied().unwrap_or(0);
        let mut g = Gb {
            rom: rom.to_vec(),
            vram: vec![0; 0x2000],
            eram: vec![0; 0x8000],
            wram: vec![0; 0x2000],
            oam: vec![0; 0xA0],
            io: vec![0; 0x80],
            hram: vec![0; 0x80],
            ie: 0,
            r: [0x00, 0x13, 0x00, 0xD8, 0x01, 0x4D, 0, 0x01],
            f: 0xB0,
            sp: 0xFFFE,
            pc: 0x0100,
            ime: false,
            ei: 0,
            halted: false,
            mbc: if t == 0 { 0 } else { 1 },
            bank: 1,
            rbank: 0,
            ram_en: false,
            div: 0xABCC,
            tacc: 0,
            lc: 0,
            wly: 0,
            stat_line: false,
            cyc: 0,
            fr: false,
            joy: 0,
            fb: vec![255; 160 * 144 * 4],
            ser: vec![],
        };
        g.io[0x40] = 0x91;
        g.io[0x47] = 0xFC;
        g.io[0x48] = 0xFF;
        g.io[0x49] = 0xFF;
        g.io[0x0F] = 0xE1;
        g
    }
