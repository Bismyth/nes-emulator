use serde::Deserialize;
use std::fs;
// adjust to your crate
use mos6502::{Bus, Cpu, CpuState};

const FLAGS: [&str; 8] = [
    "C (carry)",
    "Z (zero)",
    "I (interrupt disable)",
    "D (decimal)",
    "B (break)",
    "U (unused)",
    "V (overflow)",
    "N (negative)",
];

#[derive(Deserialize)]
struct Test {
    name: String,
    initial: State,
    #[serde(rename = "final")]
    expected: State,
    cycles: Vec<(u16, u8, String)>,
}

#[derive(Deserialize)]
struct State {
    pc: u16,
    s: u8,
    a: u8,
    x: u8,
    y: u8,
    p: u8,
    ram: Vec<(u16, u8)>,
}

struct TestBus {
    ram: Box<[u8; 0x10000]>,
    log: Vec<(u16, u8, String)>,
}

impl Bus for TestBus {
    fn read(&mut self, addr: u16) -> u8 {
        let value = self.ram[addr as usize];
        self.log.push((addr, value, "read".into()));
        value
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.ram[addr as usize] = value;
        self.log.push((addr, value, "write".into()));
    }
}

fn state_conv(state: &State) -> CpuState {
    CpuState {
        pc: state.pc,
        sp: state.s,
        a: state.a,
        x: state.x,
        y: state.y,
        p: state.p,
    }
}

fn run_opcode(opcode: u8) {
    let path = format!("tests/data/nes6502/v1/{opcode:02x}.json");
    let json = fs::read_to_string(&path).expect(&path);
    let tests: Vec<Test> = serde_json::from_str(&json).unwrap();

    for t in tests {
        let mut bus = TestBus {
            ram: Box::new([0; 0x10000]),
            log: Vec::new(),
        };
        for &(addr, val) in &t.initial.ram {
            bus.ram[addr as usize] = val;
        }

        let i = &t.initial;
        let mut cpu = Cpu::default();

        cpu.set_state(&state_conv(i));

        cpu.step(&mut bus); // one whole instruction

        let e = &t.expected;
        let s = cpu.get_state();
        let p = s.p;
        for (bit, flag) in FLAGS.iter().enumerate() {
            if bit == 4 {
                continue;
            }
            assert_eq!(
                (p >> bit) & 1,
                (e.p >> bit) & 1,
                "{}: flag {flag}, bit {bit} (got p={p:08b}, expected {:08b})",
                t.name,
                e.p
            );
        }

        assert_eq!(
            (s.pc, s.sp, s.a, s.x, s.y),
            (e.pc, e.s, e.a, e.x, e.y),
            "{}: registers (pc, s, a, x, y, p)",
            t.name
        );
        for &(addr, val) in &e.ram {
            assert_eq!(bus.ram[addr as usize], val, "{}: ram[{addr:04x}]", t.name);
        }
        assert_eq!(bus.log, t.cycles, "{}: bus cycles", t.name);
    }
}

macro_rules! opcode_tests {
    ($($name:ident => $op:literal),* $(,)?) => {$(
        #[test]
        fn $name() { run_opcode($op); }
    )*};
}

opcode_tests! {
    sha_indirect_y => 0x93,
    sha_absolute_y => 0x9f,

    tas_absolute_y => 0x9b,

    alr_immediate => 0x4b,
    arr_immediate => 0x6b,
}
