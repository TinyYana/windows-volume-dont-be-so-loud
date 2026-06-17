use std::{fs, path::PathBuf};

use crate::AppResult;

const DEFAULT_VOLUME_LIMIT: f32 = 0.1;
const LIMIT_FILE_NAME: &str = "volume-limit.txt";
const LIMIT_ENV_NAME: &str = "WINDOWS_VOLUME_DONT_BE_SO_LOUD_LIMIT";

pub(crate) fn load_volume_limit() -> AppResult<f32> {
    if let Ok(value) = std::env::var(LIMIT_ENV_NAME) {
        return parse_volume_limit(&value, LIMIT_ENV_NAME);
    }

    if let Some(path) = find_limit_file() {
        let contents = fs::read_to_string(&path)?;
        return parse_volume_limit(&contents, &path.display().to_string());
    }

    Ok(DEFAULT_VOLUME_LIMIT)
}

fn find_limit_file() -> Option<PathBuf> {
    let current_dir_path = std::env::current_dir()
        .ok()
        .map(|path| path.join(LIMIT_FILE_NAME));
    if let Some(path) = current_dir_path
        && path.is_file()
    {
        return Some(path);
    }

    let exe_dir_path = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(LIMIT_FILE_NAME)));

    exe_dir_path.filter(|path| path.is_file())
}

fn parse_volume_limit(raw: &str, source: &str) -> AppResult<f32> {
    let Some(line) = raw
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
    else {
        return Err(format!("{source} does not contain a volume limit").into());
    };

    let value_text = line.split_once('=').map_or(line, |(_, value)| value).trim();
    let limit = if let Some(percent) = value_text.strip_suffix('%') {
        percent.trim().parse::<f32>()? / 100.0
    } else {
        value_text.parse::<f32>()?
    };

    if !(0.0..=1.0).contains(&limit) || !limit.is_finite() {
        return Err(
            format!("{source} must be a number from 0.0 to 1.0, or a percent like 10%").into(),
        );
    }

    Ok(limit)
}

#[cfg(test)]
mod tests {
    use super::parse_volume_limit;

    #[test]
    fn parses_scalar_limit() {
        assert_eq!(parse_volume_limit("0.25", "test").unwrap(), 0.25);
    }

    #[test]
    fn parses_percent_limit() {
        let limit = parse_volume_limit("10%", "test").unwrap();
        assert!((limit - 0.1).abs() < f32::EPSILON);
    }

    #[test]
    fn parses_key_value_limit() {
        assert_eq!(parse_volume_limit("limit = 0.2", "test").unwrap(), 0.2);
    }

    #[test]
    fn rejects_out_of_range_limit() {
        assert!(parse_volume_limit("1.5", "test").is_err());
    }
}
