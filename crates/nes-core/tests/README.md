# AccuracyCoin tests

The AccuracyCoin integration tests require a local ROM. Place it at
`roms/AccuracyCoin.nes` in the repository root, or set `ACCURACYCOIN_ROM` to
its path. The ROM is not distributed with this repository.

Run the normally ignored tests with:

```sh
cargo test -p nes-core --test accuracycoin -- --ignored
```

Each result appears as a separate Rust test. Failures report the raw result
and AccuracyCoin's subtest code; skipped and unrun entries are ignored. The
ROM runs once per test invocation. A name filter selects which Rust results
to display, but does not reduce which ROM checks execute.

To run only one AccuracyCoin page, use its one-based menu page number:

```sh
ACCURACYCOIN_PAGE=1 cargo test -p nes-core --test accuracycoin -- --ignored
```

Only the selected page's checks execute in the ROM and appear in the Rust
test list. A Rust name filter may also be used, but the whole selected page
still executes. Pages 1-15 and 17-22 are supported. Page 16 contains
interactive display-only tests, not independent pass/fail checks.

| Page | Suite | Page | Suite |
|---|---|---|---|
| 1 | CPU behavior | 12 | CPU interrupts |
| 2 | Addressing modes | 13 | DMA |
| 3 | Unofficial SLO | 14 | APU |
| 4 | Unofficial RLA | 15 | CPU behavior 2 |
| 5 | Unofficial SRE | 16 | Power-on display (unsupported) |
| 6 | Unofficial RRA | 17 | PPU behavior |
| 7 | Unofficial SAX/LAX | 18 | PPU VBlank timing |
| 8 | Unofficial DCP | 19 | Sprite evaluation |
| 9 | Unofficial ISC | 20 | PPU miscellaneous |
| 10 | Unofficial SHA/SHS/etc. | 21 | Advanced background evaluation |
| 11 | Unofficial immediates | 22 | Advanced sprite evaluation |

For an all-page run, the harness recognizes the final results screen from its
NMI handler setup. For a single-page run, it waits until the page suite has
finished and all its result bytes are populated. It validates the selected
page's result pointers against the ROM's menu before starting. The harness
reports an error for incompatible ROM versions or if execution exceeds the
instruction limit.
The address-to-name mapping in `accuracycoin-results.toml` follows the
AccuracyCoin revision recorded in `.reference-cache/README.md`.
