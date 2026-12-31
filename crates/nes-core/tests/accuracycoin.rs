// Run with: cargo test -p nes-core --test accuracycoin -- --ignored
// Set ACCURACYCOIN_ROM to override ../../roms/AccuracyCoin.nes.
mod accuracycoin_support;

use std::{
    env,
    sync::{Arc, OnceLock},
};

use accuracycoin_support::{
    Outcome, decode_result, parse_page, read_metadata, read_pages, run_rom,
};
use libtest_mimic::{Arguments, Completion, Trial};

fn main() {
    let args = Arguments::from_args();
    let metadata = read_metadata().expect("invalid AccuracyCoin result metadata");
    let pages = read_pages(&metadata).expect("invalid AccuracyCoin page metadata");
    let page = match env::var("ACCURACYCOIN_PAGE") {
        Ok(value) => Some(parse_page(&value).unwrap_or_else(|error| {
            eprintln!("{error}");
            std::process::exit(2);
        })),
        Err(env::VarError::NotPresent) => None,
        Err(error) => {
            eprintln!("invalid ACCURACYCOIN_PAGE: {error}");
            std::process::exit(2);
        }
    };
    let selected_page = Arc::new(page.map(|page| (page, pages[&page].clone())));
    let results = Arc::new(OnceLock::new());

    let trials = metadata
        .into_iter()
        .filter(|test| {
            selected_page
                .as_ref()
                .as_ref()
                .is_none_or(|(_, addresses)| addresses.contains(&test.address))
        })
        .map(|test| {
            let results = Arc::clone(&results);
            let selected_page = Arc::clone(&selected_page);
            let name = format!("accuracycoin::${:04X} {}", test.address, test.name);
            Trial::ignorable_test(name, move || {
                let results = results.get_or_init(|| {
                    run_rom(
                        selected_page
                            .as_ref()
                            .as_ref()
                            .map(|(page, addresses)| (*page, addresses.as_slice())),
                    )
                });
                let ram = results.as_ref().map_err(|error| error.as_str())?;
                let value = ram[usize::from(test.address)];
                match decode_result(value) {
                    Outcome::Passed => Ok(Completion::Completed),
                    Outcome::NotRun => Ok(Completion::ignored_with("not run by AccuracyCoin")),
                    Outcome::Skipped => Ok(Completion::ignored_with("skipped by AccuracyCoin")),
                    Outcome::Failed(code) => Err(format!(
                        "AccuracyCoin result ${value:02X}: failing subtest {code}"
                    )
                    .into()),
                    Outcome::Invalid => {
                        Err(format!("invalid AccuracyCoin result ${value:02X}").into())
                    }
                }
            })
            .with_ignored_flag(true)
        })
        .collect();

    libtest_mimic::run(&args, trials).exit();
}
