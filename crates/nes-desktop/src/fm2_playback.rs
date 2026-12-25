fn unused() {
    let inputs = fs::read_to_string("roms/omeraras55_brandon-supermariobros-minimumpresses.fm2")
        .map_err(|_| "failed to load fm2 file")?;
    let mut lines = inputs.lines();

    let v = lines.next();
    if let Some(c) = v {
        let mut o = 0u8;
        for (c, v) in c[3..].chars().take(8).zip(0..8) {
            o |= ((c != '.') as u8) << (7 - v)
        }

        nes.set_keys(o);
    }
}
