#[derive(Clone, Copy)]
pub(super) enum Mirroring {
    Horizontal,
    Vertical,
}

pub(super) struct INESHeader {
    pub prg_rom_size: u8,
    pub chr_rom_size: u8,
    pub mirroring: Mirroring,
    pub trainer: bool,
    pub mapper: u8,
}

impl INESHeader {
    pub fn new(v: &[u8; 16]) -> Result<Self, &'static str> {
        if v[0..4] != *b"NES\x1A" {
            return Err("not an iNES file");
        }

        let nes2 = v[7] & 0x0C == 0x08;
        let dirty = !nes2 && v[12..16] != [0; 4];
        let mapper = (v[6] >> 4) | if dirty { 0 } else { v[7] & 0xF0 };

        if v[6] & 0x08 != 0 {
            return Err("alternative nametables not supported");
        }

        Ok(Self {
            mirroring: if v[6] & 0x1 == 0 {
                Mirroring::Horizontal
            } else {
                Mirroring::Vertical
            },
            trainer: (v[6] & 0x04) != 0,
            prg_rom_size: v[4],
            chr_rom_size: v[5],
            mapper,
        })
    }
}
