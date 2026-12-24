use super::header::INESHeader;

const PRG_CHUNK_SIZE: usize = 16384;
const CHR_CHUNK_SIZE: usize = 8192;

pub(super) struct CartridgeData {
    pub header: INESHeader,
    pub prg_ram: [u8; 0x2000],
    pub prg_rom: Box<[u8]>,
    pub chr: Box<[u8]>,
    pub chr_is_ram: bool,
}

impl CartridgeData {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        let header = INESHeader::new(
            data.first_chunk::<16>()
                .ok_or("data is shorter than 16 bytes")?,
        )?;
        let mut fp = 16;

        let mut prg_ram = [0; 0x2000];

        if header.trainer {
            prg_ram[0x1000..=0x11FF]
                .copy_from_slice(data.get(fp..fp + 512).ok_or("trainer data wrong size")?);
            fp += 512;
        }

        if header.prg_rom_size == 0 {
            return Err("must have at least one prg_rom page");
        }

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
            prg_ram,
            prg_rom,
            chr: chr_rom,
            chr_is_ram,
        })
    }
}
