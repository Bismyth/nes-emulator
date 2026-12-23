use std::fs;

use mos6502::{Bus, Cpu};

struct NestestBus {
    memory: [u8; 0x10000],
    cycles: usize,
}

impl NestestBus {
    fn new() -> Self {
        Self {
            memory: [0; 0x10000],
            cycles: 0,
        }
    }

    fn load_rom(&mut self, rom: &[u8]) {
        assert!(rom.len() >= 16, "invalid iNES ROM: header is missing");
        assert_eq!(&rom[..4], b"NES\x1a", "invalid iNES header");

        let prg_banks = rom[4] as usize;
        assert!(prg_banks > 0, "ROM has no PRG ROM");

        let prg_len = prg_banks * 0x4000;
        let prg = rom
            .get(16..16 + prg_len)
            .expect("ROM is shorter than its PRG ROM");

        if prg_banks == 1 {
            self.memory[0x8000..=0xBFFF].copy_from_slice(prg);
            self.memory[0xC000..=0xFFFF].copy_from_slice(prg);
        } else {
            self.memory[0x8000..=0xFFFF].copy_from_slice(prg);
        }
    }

    fn tick(&mut self) {
        self.cycles += 1;
    }
}

impl Bus for NestestBus {
    fn read(&mut self, addr: u16) -> u8 {
        self.tick();
        self.memory[addr as usize]
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.tick();
        self.memory[addr as usize] = value;
    }
}

fn nestest_rom() -> Vec<u8> {
    let rom_path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/nestest.nes");
    println!("{}", rom_path);
    fs::read(rom_path).expect("failed to read roms/nestest.nes")
}

fn nestest_log() -> String {
    let log_path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/nestest.log");
    fs::read_to_string(log_path).expect("failed to read log file")
}

fn check(actual: &str, line: &str, previous_line: Option<&str>) {
    let pc = &line[..4];
    let start = line.find("A:").unwrap();
    let end = line.find("PPU:").unwrap();
    let cyc = &line[line.find("CYC:").unwrap()..];
    let expected = format!("{pc} {}{cyc}", &line[start..end]);

    assert_eq!(
        actual,
        expected,
        "previous log: {}",
        previous_line.unwrap_or(line)
    );
}

#[test]
fn test_from_log() {
    let mut bus = NestestBus::new();
    bus.load_rom(&nestest_rom());
    let mut cpu = Cpu::default();

    cpu.reset(&mut bus);
    cpu.set_pc(0xC000);

    let log = nestest_log();
    let mut previous_line = None;

    for line in log.lines() {
        let actual = cpu.trace(bus.cycles);
        check(&actual, line, previous_line);
        cpu.step(&mut bus);
        previous_line = Some(line);
    }
}
