#![cfg(windows)]

#[test]
fn prefers_bundled_ffmpeg_then_path() {
    let resources = tempfile::tempdir().unwrap();
    let resolve = || wakenote::audio_codec::windows_ffmpeg(resources.path());
    assert_eq!(resolve(), std::path::Path::new("ffmpeg.exe"));
    let bundled = resources.path().join("ffmpeg.exe");
    std::fs::write(&bundled, []).unwrap();
    assert_eq!(resolve(), bundled);
}
