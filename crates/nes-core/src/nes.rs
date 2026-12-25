use crate::apu::Apu;
use crate::controller::Controller;

use super::bus::CpuBus;
use super::cartridge::Cartridge;
use super::ppu::Ppu;
use mos6502::Cpu;

pub struct Nes {
    ram: [u8; 0x800],
    cartridge: Cartridge,
    cpu: Cpu,
    ppu: Ppu,
    apu: Apu,
    controller: Controller,
    open_bus: u8,
}

impl Nes {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        Ok(Self {
            ram: [0; 0x800],
            cartridge: Cartridge::new(data)?,
            cpu: Cpu::default(),
            ppu: Ppu::default(),
            controller: Controller::default(),
            apu: Apu::default(),
            open_bus: 0,
        })
    }

    pub fn set_pc(&mut self, addr: u16) {
        self.cpu.set_pc(addr);
    }

    pub fn step(&mut self) {
        let irq = self.apu.irq() | self.cartridge.irq_pending();
        let nmi = self.ppu.take_nmi();
        let mut bus = CpuBus::new(
            &mut self.ram,
            &mut self.cartridge,
            &mut self.ppu,
            &mut self.controller,
            &mut self.apu,
            &mut self.open_bus,
        );
        if nmi {
            self.cpu.nmi(&mut bus);
        } else if !(irq && self.cpu.irq(&mut bus)) {
            self.cpu.step(&mut bus);
        }
    }

    pub fn reset(&mut self) {
        let mut bus = CpuBus::new(
            &mut self.ram,
            &mut self.cartridge,
            &mut self.ppu,
            &mut self.controller,
            &mut self.apu,
            &mut self.open_bus,
        );

        self.cpu.reset(&mut bus);
    }

    pub fn frame(&self) -> &[u8] {
        self.ppu.frame()
    }

    pub fn take_frame_ready(&mut self) -> bool {
        self.ppu.take_frame_ready()
    }

    pub fn set_keys(&mut self, value: u8) {
        self.controller.set_buttons(value);
    }

    pub fn set_sample_rate(&mut self, hz: u32) {
        self.apu.sample_rate = hz;
    }

    pub fn drain_samples(&mut self) -> std::vec::Drain<'_, f32> {
        self.apu.samples.drain(..)
    }

    pub fn audio_output_enabled(&mut self, enabled: bool) {
        self.apu.set_output(enabled);
    }
}
