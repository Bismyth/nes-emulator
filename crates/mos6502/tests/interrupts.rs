use mos6502::{Bus, Cpu, CpuState};

struct TestBus {
    memory: Box<[u8; 65536]>,
    cycles: Vec<(u16, bool)>,
    nmi_on_cycle: Option<usize>,
    nmi_pending: bool,
    irq_level: bool,
    irq_changes: Vec<(usize, bool)>,
}

impl TestBus {
    fn new() -> Self {
        let mut bus = Self {
            memory: Box::new([0; 65536]),
            cycles: Vec::new(),
            nmi_on_cycle: None,
            nmi_pending: false,
            irq_level: false,
            irq_changes: Vec::new(),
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
        for &(cycle, level) in &self.irq_changes {
            if cycle == self.cycles.len() {
                self.irq_level = level;
            }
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

// Mirrors the current NES instruction-boundary interrupt dispatch until the CPU
// can sample the test bus's interrupt lines during individual cycles.
fn step_with_interrupts(cpu: &mut Cpu, bus: &mut TestBus) {
    if std::mem::take(&mut bus.nmi_pending) {
        cpu.nmi(bus);
    } else if !(bus.irq_level && cpu.irq(bus)) {
        cpu.step(bus);
    }
}

#[test]
fn cli_delays_an_already_asserted_irq_until_after_the_next_instruction() {
    let mut bus = TestBus::new();
    bus.memory[0x8000..0x8003].copy_from_slice(&[0x58, 0xea, 0xea]);
    bus.irq_level = true;
    let mut cpu = cpu(0x24);

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8001);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8002);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x5678);
    assert_eq!((bus.memory[0x01fd], bus.memory[0x01fc]), (0x80, 0x02));
}

#[test]
fn sei_does_not_cancel_an_irq_polled_before_the_i_flag_changes() {
    let mut bus = TestBus::new();
    bus.memory[0x8000..0x8002].copy_from_slice(&[0x78, 0xea]);
    bus.irq_changes.push((1, true));
    let mut cpu = cpu(0x20);

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8001);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x5678);
    assert_ne!(bus.memory[0x01fb] & 0x04, 0);
    assert_eq!((bus.memory[0x01fd], bus.memory[0x01fc]), (0x80, 0x01));
}

#[test]
fn plp_delays_an_irq_when_it_clears_the_i_flag() {
    let mut bus = TestBus::new();
    bus.memory[0x8000..0x8003].copy_from_slice(&[0x28, 0xea, 0xea]);
    bus.memory[0x01fe] = 0x20;
    bus.irq_level = true;
    let mut cpu = cpu(0x24);

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8001);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8002);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x5678);
}

#[test]
fn rti_immediately_reenters_an_unacknowledged_irq() {
    let mut bus = TestBus::new();
    bus.memory[0x8000] = 0x40;
    bus.memory[0x01fb] = 0x20;
    bus.memory[0x01fc] = 0x00;
    bus.memory[0x01fd] = 0x90;
    bus.irq_level = true;
    let mut cpu = cpu(0x24);
    cpu.set_state(&CpuState {
        pc: 0x8000,
        sp: 0xfa,
        a: 0,
        x: 0,
        y: 0,
        p: 0x24,
    });

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x9000);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x5678);
    assert_eq!((bus.memory[0x01fd], bus.memory[0x01fc]), (0x90, 0x00));
    assert_eq!(bus.memory[0x01fb] & 0x14, 0);
}

#[test]
fn taken_branch_retains_irq_seen_at_its_first_poll() {
    let mut bus = TestBus::new();
    bus.memory[0x8000..0x8003].copy_from_slice(&[0xd0, 0x00, 0xea]);
    bus.irq_changes.extend([(1, true), (2, false)]);
    let mut cpu = cpu(0x20);

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8002);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x5678);
}

#[test]
fn taken_branch_does_not_poll_before_its_third_cycle() {
    let mut bus = TestBus::new();
    bus.memory[0x8000..0x8003].copy_from_slice(&[0xd0, 0x00, 0xea]);
    bus.irq_changes.extend([(2, true), (3, false)]);
    let mut cpu = cpu(0x20);

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8002);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8003);
}

#[test]
fn page_crossing_branch_polls_before_its_fourth_cycle() {
    let mut bus = TestBus::new();
    bus.memory[0x80fd..0x80ff].copy_from_slice(&[0xd0, 0x01]);
    bus.memory[0x8100] = 0xea;
    bus.irq_changes.extend([(3, true), (4, false)]);
    let mut cpu = cpu(0x20);
    cpu.set_pc(0x80fd);

    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x8100);
    step_with_interrupts(&mut cpu, &mut bus);
    assert_eq!(cpu.get_state().pc, 0x5678);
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
fn nmi_during_brk_entry_uses_nmi_vector_but_pushes_brk_return_state() {
    for cycle in 1..=4 {
        let mut bus = TestBus::new();
        bus.memory[0x8000] = 0x00;
        bus.nmi_on_cycle = Some(cycle);
        let mut cpu = cpu(0x20);

        cpu.step(&mut bus);

        assert_eq!(cpu.get_state().pc, 0x1234, "NMI on cycle {cycle}");
        assert_eq!((bus.memory[0x01fd], bus.memory[0x01fc]), (0x80, 0x02));
        assert_ne!(bus.memory[0x01fb] & 0x10, 0);
        assert_eq!(&bus.cycles[5..], &[(0xfffa, false), (0xfffb, false)]);
        assert!(!bus.nmi_pending);
    }
}

#[test]
fn nmi_during_irq_entry_uses_nmi_vector_but_pushes_irq_return_state() {
    for cycle in 1..=4 {
        let mut bus = TestBus::new();
        bus.nmi_on_cycle = Some(cycle);
        let mut cpu = cpu(0x20);

        assert!(cpu.irq(&mut bus));

        assert_eq!(cpu.get_state().pc, 0x1234, "NMI on cycle {cycle}");
        assert_eq!((bus.memory[0x01fd], bus.memory[0x01fc]), (0x80, 0x00));
        assert_eq!(bus.memory[0x01fb] & 0x10, 0);
        assert_eq!(&bus.cycles[5..], &[(0xfffa, false), (0xfffb, false)]);
        assert!(!bus.nmi_pending);
    }
}

#[test]
fn nmi_after_vector_selection_remains_pending_until_after_handler_instruction() {
    for brk in [false, true] {
        for cycle in 5..=7 {
            let mut bus = TestBus::new();
            bus.memory[0x8000] = 0x00;
            bus.memory[0x5678] = 0xea;
            bus.nmi_on_cycle = Some(cycle);
            let mut cpu = cpu(0x20);

            if brk {
                cpu.step(&mut bus);
            } else {
                assert!(cpu.irq(&mut bus));
            }
            assert_eq!(cpu.get_state().pc, 0x5678, "BRK={brk}, cycle={cycle}");
            assert!(bus.nmi_pending, "BRK={brk}, cycle={cycle}");
            step_with_interrupts(&mut cpu, &mut bus);
            assert_eq!(cpu.get_state().pc, 0x5679, "BRK={brk}, cycle={cycle}");
            step_with_interrupts(&mut cpu, &mut bus);
            assert_eq!(cpu.get_state().pc, 0x1234, "BRK={brk}, cycle={cycle}");
        }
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
