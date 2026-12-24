use mos6502::{Bus, Cpu, CpuState};

struct TestBus {
    memory: Box<[u8; 65536]>,
    cycles: Vec<(u16, bool)>,
    nmi_on_cycle: Option<usize>,
    nmi_pending: bool,
}

impl TestBus {
    fn new() -> Self {
        let mut bus = Self {
            memory: Box::new([0; 65536]),
            cycles: Vec::new(),
            nmi_on_cycle: None,
            nmi_pending: false,
        };
        bus.memory[0xfffa] = 0x34;
        bus.memory[0xfffb] = 0x12;
        bus.memory[0xfffe] = 0x78;
        bus.memory[0xffff] = 0x56;
        bus
    }

    fn cycle(&mut self, addr: u16, write: bool) {
        self.cycles.push((addr, write));
        if self.nmi_on_cycle == Some(self.cycles.len()) {
            self.nmi_pending = true;
        }
    }
}

impl Bus for TestBus {
    fn read(&mut self, addr: u16) -> u8 {
        self.cycle(addr, false);
        self.memory[addr as usize]
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.cycle(addr, true);
        self.memory[addr as usize] = value;
    }
}

fn cpu(status: u8) -> Cpu {
    let mut cpu = Cpu::default();
    cpu.set_state(&CpuState {
        pc: 0x8000,
        sp: 0xfd,
        a: 0,
        x: 0,
        y: 0,
        p: status,
    });
    cpu
}

#[test]
fn irq_and_nmi_take_seven_cycles() {
    for nmi in [false, true] {
        let mut bus = TestBus::new();
        let mut cpu = cpu(0x20);
        if nmi {
            cpu.nmi(&mut bus);
        } else {
            assert!(cpu.irq(&mut bus));
        }
        let vector = if nmi { 0xfffa } else { 0xfffe };
        assert_eq!(
            bus.cycles,
            vec![
                (0x8000, false),
                (0x8000, false),
                (0x01fd, true),
                (0x01fc, true),
                (0x01fb, true),
                (vector, false),
                (vector + 1, false),
            ]
        );
        assert_eq!(bus.memory[0x01fb] & 0x10, 0);
    }
    let mut bus = TestBus::new();
    assert!(!cpu(0x24).irq(&mut bus));
    assert!(bus.cycles.is_empty());
}

#[test]
fn nmi_hijacks_brk_and_irq_without_changing_pushed_break_flag() {
    for brk in [false, true] {
        let mut bus = TestBus::new();
        bus.nmi_on_cycle = Some(4);
        let mut cpu = cpu(0x20);
        if brk {
            cpu.step(&mut bus);
        } else {
            assert!(cpu.irq(&mut bus));
        }
        assert_eq!(cpu.get_state().pc, 0x1234);
        assert_eq!(bus.memory[0x01fb] & 0x10 != 0, brk);
        assert!(!bus.nmi_pending);
    }
}

#[test]
fn late_nmi_remains_pending_after_irq() {
    let mut bus = TestBus::new();
    bus.nmi_on_cycle = Some(5);
    let mut cpu = cpu(0x20);
    assert!(cpu.irq(&mut bus));
    assert_eq!(cpu.get_state().pc, 0x5678);
    assert!(bus.nmi_pending);
}
