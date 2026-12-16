const SIZE_UNITS: [&str; 6] = ["KB", "MB", "GB", "TB", "PB", "EB"];

const DECIMAL_PLACES: [usize; 6] = [0, 1, 2, 2, 2, 2];

pub fn human_size(bytes: u64) -> String {
    if bytes == 0 {
        return "Zero KB".into();
    }
    if bytes < 1000 {
        return if bytes == 1 {
            "1 byte".into()
        } else {
            format!("{bytes} bytes")
        };
    }

    let mut exp = ((bytes as f64).ln() / 1000f64.ln()) as usize;
    exp = exp.min(SIZE_UNITS.len());
    let mut value = round_for_unit(bytes, exp);
    if value >= 1000.0 && exp < SIZE_UNITS.len() {
        exp += 1;
        value = round_for_unit(bytes, exp);
    }

    format!(
        "{} {}",
        trim_zeros(value, DECIMAL_PLACES[exp - 1]),
        SIZE_UNITS[exp - 1]
    )
}

fn round_for_unit(bytes: u64, exp: usize) -> f64 {
    let scale = 10f64.powi(DECIMAL_PLACES[exp - 1] as i32);
    (bytes as f64 / 1000f64.powi(exp as i32) * scale).round() / scale
}

fn trim_zeros(value: f64, decimals: usize) -> String {
    let s = format!("{value:.decimals$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}
