#[allow(dead_code)]
mod accuracycoin_support;

use accuracycoin_support::{
    Outcome, decode_result, page_finished, parse_page, read_metadata, read_pages, results_handler,
    results_screen_installed, run_rom,
};

#[test]
fn decodes_result_values() {
    assert_eq!(decode_result(0x00), Outcome::NotRun);
    assert_eq!(decode_result(0x01), Outcome::Passed);
    assert_eq!(decode_result(0x05), Outcome::Passed);
    assert_eq!(decode_result(0x39), Outcome::Passed);
    assert_eq!(decode_result(0x02), Outcome::Failed("0".into()));
    assert_eq!(decode_result(0x12), Outcome::Failed("4".into()));
    assert_eq!(decode_result(0x2a), Outcome::Failed("A".into()));
    assert_eq!(decode_result(0x42), Outcome::Failed("G".into()));
    assert_eq!(decode_result(0xff), Outcome::Skipped);
    assert_eq!(decode_result(0x03), Outcome::Invalid);
    assert_eq!(decode_result(0x04), Outcome::Invalid);
}

#[test]
fn parses_all_result_metadata() {
    let results = read_metadata().unwrap();
    assert_eq!(results.len(), 150);
    assert_eq!(results[2].address, 0x0403);
    assert_eq!(results[2].name, "RAM mirroring");
    assert_eq!(results.last().unwrap().address, 0x0498);
    let pages = read_pages(&results).unwrap();
    assert_eq!(pages.len(), 21);
    assert_eq!(pages.values().map(Vec::len).sum::<usize>(), 147);
    assert_eq!(pages[&1].len(), 9);
    assert!(pages[&5].contains(&0x047f));
    assert!(pages[&15].contains(&0x046d));
}

#[test]
fn validates_page_selection() {
    assert_eq!(parse_page("1").unwrap(), 1);
    assert_eq!(parse_page("22").unwrap(), 22);
    assert!(parse_page("16").unwrap_err().contains("display-only"));
    for invalid in ["0", "23", "-1", "abc", ""] {
        assert!(parse_page(invalid).is_err(), "{invalid:?}");
    }
}

#[test]
fn page_completion_requires_restored_menu_and_all_results() {
    let mut ram = [0; 0x800];
    let addresses = [0x0403, 0x0405];
    ram[0x16] = 0xff;
    ram[0x34] = 1;
    ram[0x403] = 1;
    ram[0x405] = 1;
    assert!(!page_finished(|addr| ram[addr as usize], &addresses));
    ram[0x34] = 0;
    ram[0x16] = 0;
    assert!(!page_finished(|addr| ram[addr as usize], &addresses));
    ram[0x16] = 0xff;
    ram[0x405] = 3;
    assert!(!page_finished(|addr| ram[addr as usize], &addresses));
    ram[0x405] = 0;
    assert!(!page_finished(|addr| ram[addr as usize], &addresses));
    ram[0x405] = 0xff;
    assert!(page_finished(|addr| ram[addr as usize], &addresses));
}

#[test]
#[ignore = "requires the locally supplied AccuracyCoin ROM"]
fn selected_page_runs_only_its_checks() {
    let metadata = read_metadata().unwrap();
    let pages = read_pages(&metadata).unwrap();
    for page in [1, 15, 22] {
        let addresses = &pages[&page];
        let ram = run_rom(Some((page, addresses))).unwrap();
        for test in &metadata {
            if addresses.contains(&test.address) {
                assert_ne!(
                    ram[usize::from(test.address)],
                    0,
                    "page {page}, {}",
                    test.name
                );
            } else {
                assert_eq!(
                    ram[usize::from(test.address)],
                    0,
                    "page {page}, {}",
                    test.name
                );
            }
        }
    }
}

fn rom_with_results_handler() -> Vec<u8> {
    let mut rom = vec![0; 16 + 0x8000 + 0x2000];
    rom[..6].copy_from_slice(b"NES\x1a\x02\x01");
    rom[16..16 + 28].copy_from_slice(&[
        0xa9, 0x4c, 0x8d, 0, 7, 0xa9, 0xbf, 0x8d, 1, 7, 0xa9, 0xdf, 0x8d, 2, 7, 0x20, 0, 0, 0xa9,
        8, 0x8d, 5, 0x20, 0xa9, 0, 0x8d, 5, 0x20,
    ]);
    rom
}

#[test]
fn finds_the_results_screen_handler_and_rejects_bad_signatures() {
    let mut rom = rom_with_results_handler();
    assert_eq!(results_handler(&rom).unwrap(), 0xdfbf);
    let signature = rom[16..44].to_vec();
    rom[44..72].copy_from_slice(&signature);
    assert!(results_handler(&rom).unwrap_err().contains("ambiguous"));
    rom[16] = 0;
    rom[44] = 0;
    assert!(results_handler(&rom).unwrap_err().contains("not found"));
    assert!(results_handler(b"not a rom").is_err());
}

#[test]
fn temporary_zero_page_clear_does_not_signal_completion() {
    let mut ram = [0; 0x800];
    let handler = 0xdfbf;
    assert!(!results_screen_installed(
        |addr| ram[addr as usize],
        handler
    ));
    ram[0x700..0x703].copy_from_slice(&[0x4c, 0xbf, 0xdf]);
    ram[0x35] = 1;
    assert!(!results_screen_installed(
        |addr| ram[addr as usize],
        handler
    ));
    ram[0x35] = 0;
    assert!(results_screen_installed(|addr| ram[addr as usize], handler));
}
