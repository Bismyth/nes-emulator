use crate::apu::Apu;
use crate::cartridge::Cartridge;
use crate::controller::Controller;
use crate::ppu::Ppu;
use mos6502::Bus;

pub(crate) struct CpuBus<'a> {
    ram: &'a mut [u8; 0x800],
    cartridge: &'a mut Cartridge,
    ppu: &'a mut Ppu,
    controller: &'a mut Controller,
    apu: &'a mut Apu,
    open_bus: &'a mut u8,
}

impl<'a> CpuBus<'a> {
    pub(crate) fn new(
        ram: &'a mut [u8; 0x800],
        cartridge: &'a mut Cartridge,
        ppu: &'a mut Ppu,
        controller: &'a mut Controller,
        apu: &'a mut Apu,
        open_bus: &'a mut u8,
    ) -> Self {
        Self {
            ram,
            cartridge,
            ppu,
            controller,
            apu,
            open_bus,
        }
    }

    fn tick(&mut self) {
        self.apu.tick();
        for _ in 0..3 {
            self.ppu.tick(self.cartridge);
        }
    }

    fn read_cycle(&mut self, addr: u16) -> u8 {
        self.tick();
        let value = match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize],
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.read(self.cartridge, target)
            }
            0x4015 => return (self.apu.read_status() & 0xDF) | (*self.open_bus & 0x20),
            0x4016 => (*self.open_bus & 0xE0) | self.controller.read(),
            0x4017 => *self.open_bus & 0xE0,
            0x5000..=0xFFFF => self.cartridge.cpu_read(addr).unwrap_or(*self.open_bus),
            _ => *self.open_bus,
        };
        *self.open_bus = value;
        value
    }

    fn read_cpu(&mut self, addr: u16) -> (u8, bool) {
        let mut halted = false;
        if let Some(dma_addr) = self.apu.get_address() {
            halted = true;
            self.read_cycle(addr);
            self.read_cycle(addr);
            if !self.apu.get_cycle() {
                self.read_cycle(addr);
            }
            let value = self.read_cycle(dma_addr);
            self.apu.receive_byte(value);
        }
        (self.read_cycle(addr), halted)
    }
}

impl Bus for CpuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.read_cpu(addr).0
    }

    fn read_with_halt(&mut self, addr: u16) -> (u8, bool) {
        self.read_cpu(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.tick();
        *self.open_bus = value;

        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize] = value,
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.write(self.cartridge, target, value);
            }
            0x4000..=0x4013 | 0x4015 | 0x4017 => self.apu.write(addr, value),
            0x4014 => {
                let page = (value as u16) << 8;
                self.tick();
                for i in 0..=255 {
                    let byte = self.read(page | i);
                    self.write(0x2004, byte);
                }
            }

            0x4016 => self.controller.write(value),
            0x5000..=0xFFFF => {
                self.cartridge.cpu_write(addr, value);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mos6502::{Cpu, CpuState};

    #[test]
    fn implied_dummy_status_read_preserves_open_bus_and_clears_frame_irq() {
        for opcode in [0x88, 0xa8] {
            let mut rom = vec![0; 16 + 0x4000];
            rom[..4].copy_from_slice(b"NES\x1a");
            rom[4] = 1;
            let mut cartridge = Cartridge::new(&rom).unwrap();
            let mut ram = [0; 0x800];
            let mut ppu = Ppu::default();
            let mut controller = Controller::default();
            let mut apu = Apu::default();
            apu.set_output(false);
            for _ in 0..29_829 {
                apu.tick();
            }
            assert!(apu.irq());

            let mut open_bus = opcode;
            let mut bus = CpuBus::new(
                &mut ram,
                &mut cartridge,
                &mut ppu,
                &mut controller,
                &mut apu,
                &mut open_bus,
            );
            let mut cpu = Cpu::default();
            cpu.set_state(&CpuState {
                pc: 0x4014,
                sp: 0xff,
                a: 0xa5,
                x: 0,
                y: 0xa5,
                p: 0x24,
            });
            cpu.step(&mut bus);

            let state = cpu.get_state();
            assert_eq!(state.pc, 0x4015);
            assert_eq!(state.y, if opcode == 0x88 { 0xa4 } else { 0xa5 });
            assert!(!bus.apu.irq());
            assert_eq!(*bus.open_bus, opcode);
            assert_eq!(bus.read(0x4015), opcode & 0x20);
            assert_eq!(*bus.open_bus, opcode);
            assert_eq!(bus.read(0x4017), opcode & 0xe0);
        }
    }

    #[test]
    fn status_read_does_not_change_open_bus_on_page_crossing() {
        let mut rom = vec![0; 16 + 0x4000];
        rom[..4].copy_from_slice(b"NES\x1a");
        rom[4] = 1;
        let mut cartridge = Cartridge::new(&rom).unwrap();
        let mut ram = [0; 0x800];
        ram[..3].copy_from_slice(&[0xbd, 0xff, 0x40]);
        let mut ppu = Ppu::default();
        let mut controller = Controller::default();
        let mut apu = Apu::default();
        let mut open_bus = 0;
        let mut bus = CpuBus::new(
            &mut ram,
            &mut cartridge,
            &mut ppu,
            &mut controller,
            &mut apu,
            &mut open_bus,
        );
        let mut cpu = Cpu::default();
        cpu.set_state(&CpuState {
            pc: 0,
            sp: 0xff,
            a: 0,
            x: 0x16,
            y: 0,
            p: 0x24,
        });
        cpu.step(&mut bus);
        assert_eq!(cpu.get_state().a, 0x40);
    }

    #[test]
    fn jsr_from_apu_status_uses_controller_port_bus_bits() {
        let mut rom = vec![0; 16 + 0x4000];
        rom[..4].copy_from_slice(b"NES\x1a");
        rom[4] = 1;
        let mut cartridge = Cartridge::new(&rom).unwrap();
        let mut ram = [0; 0x800];
        let mut ppu = Ppu::default();
        let mut controller = Controller::default();
        controller.write(1);
        controller.write(0);
        for _ in 0..8 {
            controller.read();
        }
        let mut apu = Apu::default();
        let mut open_bus = 0xa8;
        let mut bus = CpuBus::new(
            &mut ram,
            &mut cartridge,
            &mut ppu,
            &mut controller,
            &mut apu,
            &mut open_bus,
        );
        let mut cpu = Cpu::default();
        cpu.set_state(&CpuState {
            pc: 0x4014,
            sp: 0xe2,
            a: 0xa5,
            x: 0,
            y: 0,
            p: 0x24,
        });
        cpu.step(&mut bus);
        cpu.step(&mut bus);
        assert_eq!(cpu.get_state().pc, 0x00a1);
        assert_eq!(bus.ram[0x01e2], 0x40);
        assert_eq!(bus.ram[0x01e1], 0x17);
    }
}
