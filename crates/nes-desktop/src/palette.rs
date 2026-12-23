use std::fs;

pub fn get_palette(file_path: &str) -> Result<[u32; 64], &'static str> {
    let bytes = fs::read(file_path).map_err(|_| "failed to load palette")?;

    let mut result = [0u32; 64];

    for x in 0..64 {
        let r = bytes[x * 3];
        let g = bytes[x * 3 + 1];
        let b = bytes[x * 3 + 2];

        result[x] = ((r as u32) << 16) | ((g as u32) << 8) | b as u32
    }

    Ok(result)
}
