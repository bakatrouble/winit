use std::path::PathBuf;

/// Parse local file URLs from a Wayland text/uri-list payload.
pub fn paths(data: &[u8]) -> Vec<PathBuf> {
    let Ok(text) = std::str::from_utf8(data) else { return Vec::new() };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| url::Url::parse(line).ok())
        .filter(|url| url.scheme() == "file")
        .filter_map(|url| url.to_file_path().ok())
        .filter(|path| !path.as_os_str().as_encoded_bytes().contains(&0))
        .collect()
}
