#[path = "../src/platform_impl/linux/wayland/file_drop/uri_list.rs"]
mod uri_list;

#[test]
fn parses_local_files_and_ignores_non_files() {
    let data = b"# comment\r\nfile:///tmp/hello%20world.mkv\r\nfile://localhost/tmp/a.mp4\nhttps://example.com/a\nfile://remote/tmp/a\n";
    assert_eq!(
        uri_list::paths(data),
        vec![std::path::PathBuf::from("/tmp/hello world.mkv"), std::path::PathBuf::from("/tmp/a.mp4")]
    );
}

#[test]
fn rejects_invalid_utf8_and_nul_paths() {
    assert!(uri_list::paths(b"\xff").is_empty());
    assert!(uri_list::paths(b"file:///tmp/%00bad").is_empty());
}
