struct INESHeader {
    prg_rom_size: u8,
    // chr_rom_size: u8,
    // mapper: u8,
}

impl INESHeader {
    pub fn new(v: &[u8; 16]) -> Self {
        // let mapper = (v[7] & 0xF0) | (v[6] >> 4);
        Self {
            prg_rom_size: v[4],
            // chr_rom_size: v[5],
            // mapper,
        }
    }
}

const PRG_CHUNK_SIZE: usize = 16384;
// const CHR_CHUNK_SIZE: usize = 8192;

struct CartridgeData {
    // header: INESHeader,
    prg_rom: Box<[u8]>,
    // chr_rom: Box<[u8]>,
}

impl CartridgeData {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        let header = INESHeader::new(
            data.first_chunk::<16>()
                .ok_or("data is shorter than 16 bytes")?,
        );
        let fp = 16;

        let prg_len = header.prg_rom_size as usize * PRG_CHUNK_SIZE;
        let prg_rom: Box<[u8]> = data
            .get(fp..fp + prg_len)
            .ok_or("PRG ROM too short")?
            .into();

        // fp += prg_len;

        // let chr_len = header.chr_rom_size as usize * CHR_CHUNK_SIZE;
        // let chr_rom: Box<[u8]> = data
        //     .get(fp..fp + chr_len)
        //     .ok_or("CHR ROM too short")?
        //     .into();

        Ok(Self {
            // header,
            prg_rom,
            // chr_rom,
        })
    }
}

struct Mapper0 {
    data: CartridgeData,
}

// trait Mapper {}

impl Mapper0 {
    fn read_prg_byte(&self, addr: u16) -> u8 {
        debug_assert!(addr >= 0x8000);
        let offset = (addr - 0x8000) as usize;
        self.data.prg_rom[offset % self.data.prg_rom.len()]
    }
}

pub struct Cartridge {
    mapper: Mapper0,
}

impl Cartridge {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        let data = CartridgeData::new(data)?;
        Ok(Self {
            mapper: Mapper0 { data },
        })
    }

    pub fn read_prg_byte(&self, addr: u16) -> u8 {
        self.mapper.read_prg_byte(addr)
    }
}
