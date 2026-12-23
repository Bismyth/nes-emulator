#[derive(Clone, Copy)]
enum Mirroring {
    Horizontal,
    Vertical,
}

struct INESHeader {
    prg_rom_size: u8,
    chr_rom_size: u8,
    mirroring: Mirroring,
    mapper: u8,
}

impl INESHeader {
    pub fn new(v: &[u8; 16]) -> Self {
        let mapper = (v[7] & 0xF0) | (v[6] >> 4);

        Self {
            mirroring: if v[6] & 0x1 == 0 {
                Mirroring::Horizontal
            } else {
                Mirroring::Vertical
            },
            prg_rom_size: v[4],
            chr_rom_size: v[5],
            mapper,
        }
    }
}

const PRG_CHUNK_SIZE: usize = 16384;
const CHR_CHUNK_SIZE: usize = 8192;

struct CartridgeData {
    header: INESHeader,
    prg_rom: Box<[u8]>,
    chr_rom: Box<[u8]>,
    chr_is_ram: bool,
}

impl CartridgeData {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        let header = INESHeader::new(
            data.first_chunk::<16>()
                .ok_or("data is shorter than 16 bytes")?,
        );
        let mut fp = 16;

        let prg_len = header.prg_rom_size as usize * PRG_CHUNK_SIZE;
        let prg_rom: Box<[u8]> = data
            .get(fp..fp + prg_len)
            .ok_or("PRG ROM too short")?
            .into();

        fp += prg_len;

        let chr_len = header.chr_rom_size as usize * CHR_CHUNK_SIZE;
        let chr_is_ram = header.chr_rom_size == 0;
        let chr_rom: Box<[u8]> = if chr_is_ram {
            vec![0; CHR_CHUNK_SIZE].into_boxed_slice()
        } else {
            data.get(fp..fp + chr_len)
                .ok_or("CHR ROM too short")?
                .into()
        };

        Ok(Self {
            header,
            prg_rom,
            chr_rom,
            chr_is_ram,
        })
    }
}

struct Mapper0 {
    data: CartridgeData,
}

trait Mapper: Send {
    fn cpu_read(&mut self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, value: u8);
    fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> u8;
    fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]);
}

impl Mapper0 {
    fn mirror(&self, addr: u16) -> usize {
        let addr = addr as usize;
        let table = match self.data.header.mirroring {
            Mirroring::Vertical => (addr >> 10) & 1,
            Mirroring::Horizontal => (addr >> 11) & 1,
        };
        (table << 10) | (addr & 0x03FF)
    }
}

impl Mapper for Mapper0 {
    fn cpu_read(&mut self, addr: u16) -> u8 {
        // debug_assert!(addr >= 0x8000);
        let offset = (addr - 0x8000) as usize;
        self.data.prg_rom[offset % self.data.prg_rom.len()]
    }

    fn cpu_write(&mut self, _: u16, _: u8) {
        // debug_assert!(addr >= 0x8000);

        // let offset = (addr - 0x8000) as usize;
        // self.data.prg_rom[offset % self.data.prg_rom.len()] = value;
    }

    fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.data.chr_rom[addr as usize],
            _ => vram[self.mirror(addr)],
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]) {
        match addr {
            0x0000..=0x1FFF => {
                if self.data.chr_is_ram {
                    self.data.chr_rom[addr as usize] = value;
                }
            }
            _ => vram[self.mirror(addr)] = value,
        }
    }
}

pub struct Cartridge {
    mapper: Box<dyn Mapper>,
}

impl Cartridge {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        let data = CartridgeData::new(data)?;

        let m = match data.header.mapper {
            0 => Ok(Mapper0 { data }),
            _ => Err("unsupported mapper"),
        }?;

        Ok(Self {
            mapper: Box::new(m),
        })
    }

    pub fn cpu_read(&mut self, addr: u16) -> u8 {
        self.mapper.cpu_read(addr)
    }

    pub fn cpu_write(&mut self, addr: u16, value: u8) {
        self.mapper.cpu_write(addr, value);
    }

    pub fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> u8 {
        self.mapper.ppu_read(addr, vram)
    }

    pub fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]) {
        self.mapper.ppu_write(addr, value, vram);
    }
}
