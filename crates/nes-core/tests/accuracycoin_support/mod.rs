use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::PathBuf,
    str::FromStr,
};

use nes_core::Nes;
use toml_edit::DocumentMut;

const START_BUTTON: u8 = 1 << 3;
const A_BUTTON: u8 = 1;
const RIGHT_BUTTON: u8 = 1 << 7;
const RUNNING_ALL_TESTS: u16 = 0x0035;
const RUNNING_PAGE: u16 = 0x0034;
const PAGE_INDEX: u16 = 0x0014;
const MENU_CURSOR: u16 = 0x0016;
const CONTROLLER: u16 = 0x0018;
const MAX_STEPS: usize = 100_000_000;

pub struct TestResult {
    pub address: u16,
    pub name: String,
}

pub fn parse_page(value: &str) -> Result<u8, String> {
    let page = value
        .parse::<u8>()
        .map_err(|_| format!("invalid AccuracyCoin page {value:?}; expected 1 through 22"))?;
    if page == 16 {
        return Err("AccuracyCoin page 16 contains interactive display-only tests and cannot run headlessly".into());
    }
    if !(1..=22).contains(&page) {
        return Err(format!(
            "invalid AccuracyCoin page {value:?}; expected 1 through 22"
        ));
    }
    Ok(page)
}

pub fn read_pages(metadata: &[TestResult]) -> Result<BTreeMap<u8, Vec<u16>>, String> {
    let document = DocumentMut::from_str(include_str!("../accuracycoin-results.toml"))
        .map_err(|error| format!("invalid TOML: {error}"))?;
    let pages = document
        .get("pages")
        .and_then(|item| item.as_table())
        .ok_or("missing [pages] table")?;
    let known: BTreeSet<_> = metadata.iter().map(|test| test.address).collect();
    let mut seen = BTreeSet::new();
    let mut result = BTreeMap::new();
    for (number, entries) in pages {
        let page = parse_page(number)?;
        let entries = entries
            .as_array()
            .ok_or_else(|| format!("page {page} must be an array"))?;
        let mut addresses = Vec::new();
        for entry in entries {
            let raw = entry
                .as_str()
                .ok_or_else(|| format!("page {page} address must be a string"))?;
            let address = raw
                .strip_prefix('$')
                .ok_or_else(|| format!("invalid page {page} address {raw:?}"))?;
            let address = u16::from_str_radix(address, 16)
                .map_err(|error| format!("invalid page {page} address {raw:?}: {error}"))?;
            if !known.contains(&address) || !seen.insert(address) {
                return Err(format!("unknown or duplicate page result ${address:04X}"));
            }
            addresses.push(address);
        }
        if addresses.is_empty() {
            return Err(format!("page {page} has no result addresses"));
        }
        result.insert(page, addresses);
    }
    for page in (1..=22).filter(|page| *page != 16) {
        if !result.contains_key(&page) {
            return Err(format!("missing AccuracyCoin page {page}"));
        }
    }
    Ok(result)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed(String),
    Skipped,
    NotRun,
    Invalid,
}

pub fn decode_result(value: u8) -> Outcome {
    match value {
        0 => Outcome::NotRun,
        0xff => Outcome::Skipped,
        value if value & 3 == 1 => Outcome::Passed,
        value if value & 3 == 2 => {
            let code = u32::from(value >> 2);
            let code = char::from_digit(code, 36)
                .map(|c| c.to_ascii_uppercase().to_string())
                .unwrap_or_else(|| format!("0x{code:X}"));
            Outcome::Failed(code)
        }
        _ => Outcome::Invalid,
    }
}

pub fn read_metadata() -> Result<Vec<TestResult>, String> {
    let document = DocumentMut::from_str(include_str!("../accuracycoin-results.toml"))
        .map_err(|error| format!("invalid TOML: {error}"))?;
    let tests = document
        .get("tests")
        .and_then(|item| item.as_table())
        .ok_or("missing [tests] table")?;
    let mut addresses = BTreeSet::new();
    let mut results = Vec::with_capacity(tests.len());
    for (address, name) in tests {
        let address = address
            .strip_prefix('$')
            .ok_or_else(|| format!("result address {address:?} must start with '$'"))?;
        let address = u16::from_str_radix(address, 16)
            .map_err(|error| format!("invalid result address {address:?}: {error}"))?;
        if !(0x0400..=0x04ff).contains(&address) || !addresses.insert(address) {
            return Err(format!(
                "duplicate or out-of-range result address ${address:04X}"
            ));
        }
        let name = name
            .as_str()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| format!("missing test name for ${address:04X}"))?
            .to_owned();
        results.push(TestResult { address, name });
    }
    if results.is_empty() {
        return Err("result metadata has no tests".into());
    }
    results.sort_by_key(|test| test.address);
    Ok(results)
}

fn accuracycoin_rom_path() -> PathBuf {
    env::var_os("ACCURACYCOIN_ROM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../roms/AccuracyCoin.nes")
        })
}

// Identify the ROM code that installs the results screen's NMI handler.
pub fn results_handler(rom: &[u8]) -> Result<u16, String> {
    if rom.get(..6) != Some(&b"NES\x1a\x02\x01"[..])
        || rom.get(6).is_none_or(|flags| flags & 0xf4 != 0)
        || rom.get(7).is_none_or(|flags| flags & 0xf0 != 0)
    {
        return Err("expected an NROM AccuracyCoin ROM with 32 KiB PRG and 8 KiB CHR".into());
    }
    let prg = rom
        .get(16..16 + 0x8000)
        .ok_or("AccuracyCoin ROM PRG data is truncated")?;
    let matches: Vec<_> = prg
        .windows(28)
        .filter(|code| {
            code[..6] == [0xa9, 0x4c, 0x8d, 0x00, 0x07, 0xa9]
                && code[7..11] == [0x8d, 0x01, 0x07, 0xa9]
                && code[12..16] == [0x8d, 0x02, 0x07, 0x20]
                && code[18..28] == [0xa9, 0x08, 0x8d, 0x05, 0x20, 0xa9, 0x00, 0x8d, 0x05, 0x20]
        })
        .map(|code| u16::from_le_bytes([code[6], code[11]]))
        .collect();
    match matches.as_slice() {
        [handler] if *handler >= 0x8000 => Ok(*handler),
        [] => Err("AccuracyCoin results-screen handler signature not found".into()),
        _ => Err("AccuracyCoin results-screen handler signature is ambiguous or invalid".into()),
    }
}

pub fn results_screen_installed(ram: impl Fn(u16) -> u8, handler: u16) -> bool {
    let [low, high] = handler.to_le_bytes();
    ram(RUNNING_ALL_TESTS) == 0 && ram(0x0700) == 0x4c && ram(0x0701) == low && ram(0x0702) == high
}

pub fn page_finished(ram: impl Fn(u16) -> u8, addresses: &[u16]) -> bool {
    ram(RUNNING_PAGE) == 0
        && ram(MENU_CURSOR) == 0xff
        && addresses
            .iter()
            .all(|&address| !matches!(ram(address), 0 | 3))
}

fn wait_until(
    nes: &mut Nes,
    steps: &mut usize,
    phase: &str,
    predicate: impl Fn(&Nes) -> bool,
) -> Result<(), String> {
    while !predicate(nes) {
        if *steps >= MAX_STEPS {
            return Err(format!(
                "AccuracyCoin {phase} timed out after {MAX_STEPS} instructions; page=${:02X}, cursor=${:02X}, running-page=${:02X}",
                nes.peek_cpu_ram(PAGE_INDEX),
                nes.peek_cpu_ram(MENU_CURSOR),
                nes.peek_cpu_ram(RUNNING_PAGE)
            ));
        }
        nes.step();
        *steps += 1;
    }
    Ok(())
}

pub fn run_rom(page: Option<(u8, &[u16])>) -> Result<Vec<u8>, String> {
    let rom_path = accuracycoin_rom_path();
    let rom = fs::read(&rom_path)
        .map_err(|error| format!("failed to read {}: {error}", rom_path.display()))?;
    let handler = results_handler(&rom)?;
    let mut nes = Nes::new(&rom).map_err(|error| format!("failed to load ROM: {error}"))?;
    nes.audio_output_enabled(false);
    nes.reset();

    let mut steps = 0;
    while nes.peek_cpu_ram(0x0700) != 0x4c && steps < MAX_STEPS {
        nes.step();
        steps += 1;
    }
    if steps == MAX_STEPS {
        return Err(format!(
            "AccuracyCoin main menu did not initialize in {MAX_STEPS} instructions"
        ));
    }

    if let Some((page_number, addresses)) = page {
        for target in 1..page_number {
            nes.set_keys(RIGHT_BUTTON);
            wait_until(&mut nes, &mut steps, "page navigation", |nes| {
                nes.peek_cpu_ram(PAGE_INDEX) == target
            })?;
            nes.set_keys(0);
            wait_until(&mut nes, &mut steps, "controller release", |nes| {
                nes.peek_cpu_ram(CONTROLLER) == 0
            })?;
        }
        wait_until(&mut nes, &mut steps, "loading the selected page", |nes| {
            nes.peek_cpu_ram(MENU_CURSOR) == 0xff
                && usize::from(nes.peek_cpu_ram(0x17)) == addresses.len()
                && addresses.iter().enumerate().all(|(index, address)| {
                    let pointer = 0x80 + index as u16 * 2;
                    u16::from_le_bytes([nes.peek_cpu_ram(pointer), nes.peek_cpu_ram(pointer + 1)])
                        == *address
                })
        })?;
        nes.set_keys(A_BUTTON);
        wait_until(&mut nes, &mut steps, "page suite start", |nes| {
            nes.peek_cpu_ram(RUNNING_PAGE) == 1
        })?;
        nes.set_keys(0);
        wait_until(&mut nes, &mut steps, "page suite completion", |nes| {
            page_finished(|address| nes.peek_cpu_ram(address), addresses)
        })?;
        return Ok((0..0x0800)
            .map(|address| nes.peek_cpu_ram(address))
            .collect());
    }

    nes.set_keys(START_BUTTON);
    while nes.peek_cpu_ram(RUNNING_ALL_TESTS) == 0 && steps < MAX_STEPS {
        nes.step();
        steps += 1;
    }
    if steps == MAX_STEPS {
        return Err(format!(
            "AccuracyCoin suite did not start in {MAX_STEPS} instructions"
        ));
    }

    nes.set_keys(0);
    while !results_screen_installed(|address| nes.peek_cpu_ram(address), handler)
        && steps < MAX_STEPS
    {
        nes.step();
        steps += 1;
    }
    if steps == MAX_STEPS {
        return Err(format!(
            "AccuracyCoin results screen did not appear in {MAX_STEPS} instructions; running=${:02X}, page=${:02X}, test=${:02X}",
            nes.peek_cpu_ram(RUNNING_ALL_TESTS),
            nes.peek_cpu_ram(0x14),
            nes.peek_cpu_ram(0x16)
        ));
    }

    Ok((0..0x0800)
        .map(|address| nes.peek_cpu_ram(address))
        .collect())
}
