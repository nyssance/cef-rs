use download_cef::{check_archive_json, extract_target_archive, CefFile};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "cef-archive-contract-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn recognizes_both_upstream_and_unified_sdk_versions() {
    let dir = Directory::new();
    for name in [
        "cef_binary_158.0.25+g3ac7d76+chromium-158.0.8127.0_windows64_minimal.tar.bz2",
        "ny-cef-158.0.25-macos-arm64.tar.bz2",
        "ny-cef-158.0.25-windows-x64.tar.bz2",
        "ny-cef-158.0.25-h264-aac-macos-arm64.tar.bz2",
        "ny-cef-158.0.25-h264-aac-windows-x64.tar.bz2",
    ] {
        CefFile {
            file_type: "minimal".into(),
            name: name.into(),
            sha1: "unused".into(),
        }
        .write_archive_json(&dir.0)
        .unwrap();
        check_archive_json("158.0.25", dir.0.to_str().unwrap()).unwrap();
        assert!(check_archive_json("158.0.24", dir.0.to_str().unwrap()).is_err());
    }
}

#[test]
fn extracts_unified_archives_for_both_supported_platforms() {
    for (target, platform) in [
        ("aarch64-apple-darwin", "macos-arm64"),
        ("x86_64-pc-windows-msvc", "windows-x64"),
    ] {
        let dir = Directory::new();
        let root = format!("ny-cef-158.0.25-{platform}");
        let archive = dir.0.join(format!("{root}.tar.bz2"));
        let encoder = bzip2::write::BzEncoder::new(
            fs::File::create(&archive).unwrap(),
            bzip2::Compression::default(),
        );
        let mut tar = tar::Builder::new(encoder);
        for name in [
            "Release/binary",
            "Resources/resource",
            "cmake/config",
            "include/header",
            "libcef_dll/source",
            "CMakeLists.txt",
            "CREDITS.html",
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(7);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append_data(&mut header, format!("{root}/{name}"), &b"payload"[..])
                .unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
        let output = dir.0.join("output");
        fs::create_dir(&output).unwrap();
        let sdk = extract_target_archive(target, &archive, &output, false).unwrap();
        assert_eq!(fs::read(sdk.join("binary")).unwrap(), b"payload");
        assert_eq!(fs::read(sdk.join("include/header")).unwrap(), b"payload");
        if platform == "windows-x64" {
            assert_eq!(fs::read(sdk.join("resource")).unwrap(), b"payload");
        }
        CefFile::try_from(archive.as_path())
            .unwrap()
            .write_archive_json(&sdk)
            .unwrap();
        check_archive_json("158.0.25", sdk.to_str().unwrap()).unwrap();
    }
}
