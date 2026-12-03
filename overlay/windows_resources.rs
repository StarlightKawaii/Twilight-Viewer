/// Link a validated COFF resource directly, without an intermediate archive.
/// The cross-build's archived copy survived while its loose input was cleared;
/// a resource for one executable does not need that archiving step.
fn windows_gnullvm_resources(icon: &Path, display: &str, numeric: &str) {
    let out =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    let rc = out.join("twilight_resources.rc");
    let object = out.join("twilight_resources.obj");
    let quote = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let numbers: Vec<u16> = numeric
        .split('.')
        .map(|s| s.parse().expect("Version components are u16"))
        .collect();
    assert_eq!(numbers.len(), 4, "Windows needs a four-part version");
    let version = numbers
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let text = r#"#pragma code_page(65001)
1 VERSIONINFO
FILEVERSION @VERSION@
PRODUCTVERSION @VERSION@
FILEOS 0x40004
FILETYPE 0x1
FILESUBTYPE 0x0
FILEFLAGSMASK 0x3f
FILEFLAGS 0x0
{
BLOCK "StringFileInfo"
{
BLOCK "000004b0"
{
VALUE "FileDescription", "Twilight Viewer"
VALUE "FileVersion", "@DISPLAY@"
VALUE "OriginalFilename", "twilight-viewer.exe"
VALUE "ProductName", "Twilight Viewer"
VALUE "ProductVersion", "@DISPLAY@"
}
}
BLOCK "VarFileInfo" { VALUE "Translation", 0x0, 0x04b0 }
}
1 ICON "@ICON@"
"#
    .replace("@VERSION@", &version)
    .replace("@DISPLAY@", &quote(display))
    .replace("@ICON@", &quote(&icon.to_string_lossy()));
    std::fs::write(&rc, text).expect("Write Windows version resource");
    let compiler = std::env::var("WINDRES").expect("Set the Windows resource compiler");
    let status = std::process::Command::new(compiler)
        .args(["--target", "pe-x86-64", "-J", "rc", "-O", "coff", "-i"])
        .arg(&rc)
        .arg("-o")
        .arg(&object)
        .status()
        .expect("Run Windows resource compiler");
    assert!(status.success(), "Cannot compile Windows resources");
    let header = std::fs::read(&object).expect("Read compiled resource");
    assert!(
        header.starts_with(&[0x64, 0x86]),
        "Windows resource must be a real x64 COFF object"
    );
    println!(
        "cargo:rustc-link-arg-bin=aurora-viewer={}",
        object.display()
    );
}
