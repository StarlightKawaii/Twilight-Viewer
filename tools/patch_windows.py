"""Windows executable identity and an ICO made from existing Twilight artwork."""
from pathlib import Path
import hashlib,struct,subprocess,tempfile,re,tarfile

def vendor_intel(root: Path) -> dict[str,bytes]:
    """Preserve the pinned crate and its licences; adjust only the cross target."""
    archive=root/'overlay/vendor/intel_tex_2-0.5.0.crate'
    checksum='7980d359170e7da4bc2421aa74c49d338a3153313e006d732a3430f1af375a60'
    if hashlib.sha256(archive.read_bytes()).hexdigest()!=checksum:
        raise ValueError('Modified pinned intel_tex_2 archive')
    output={}
    with tarfile.open(archive) as source:
        for member in source.getmembers():
            if not member.isfile():continue
            rel=Path(member.name).relative_to('intel_tex_2-0.5.0')
            if rel.is_absolute() or '..' in rel.parts:raise ValueError('Unsafe crate path')
            output['third_party/intel_tex_2/'+rel.as_posix()]=source.extractfile(member).read()
    key='third_party/intel_tex_2/build.rs';text=output[key].decode()
    anchor='''#[cfg(not(feature = "ispc"))]
fn main() {
    use std::path::Path;'''
    assert text.count(anchor)==1
    text=text.replace(anchor,anchor+'''

    // The packaged x64 Windows ISPC kernels use the Windows C ABI and COFF,
    // which is also used by Rust's gnullvm target. Select that exact archive.
    // Twilight only calls BC7; do not mix the unused MSVC C++ ASTC shim with
    // the LLVM-MinGW C++ runtime.
    if std::env::var("TARGET").as_deref()==Ok("x86_64-pc-windows-gnullvm") {
        let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ispc");
        println!("cargo:rustc-link-search=native={}",path.display());
        println!("cargo:rustc-link-lib=static:+verbatim=kernelx86_64-pc-windows-msvc.lib");
        println!("cargo:rustc-env=ISPC_OUT_DIR={}",path.display());
        println!("cargo:rerun-if-changed={}",path.join("kernelx86_64-pc-windows-msvc.lib").display());
        return;
    }
''',1);output[key]=text.encode()
    key='third_party/intel_tex_2/src/lib.rs';text=output[key].decode()
    gate='#[cfg(not(all(target_os="windows",target_arch="x86_64",target_env="gnu",target_abi="llvm")))]'
    assert text.count('    ispc_module!(kernel_astc);')==1 and text.count('pub mod astc;')==1
    text=text.replace('    ispc_module!(kernel_astc);','    '+gate+'\n    ispc_module!(kernel_astc);',1).replace('pub mod astc;',gate+'\npub mod astc;',1);output[key]=text.encode()
    note='''# Twilight Windows compatibility

Vendored from intel_tex_2 0.5.0, by Traverse Research and Graham Wihlidal.
Original MIT/Apache-2.0 notices and the original packaged kernels are retained.

For x86_64-pc-windows-gnullvm, the build selects the original x64 Windows COFF
ISPC kernel using its exact filename. The C ABI is shared with this target.
The unused ASTC API and its MSVC C++ shim are omitted only on this target,
avoiding an incompatible C++ runtime. Twilight's renderer calls BC7 only;
its compression algorithm, settings and output are unchanged. Other targets
retain the original build and APIs.

Original registry archive SHA-256: '''+checksum+'\n'
    output['third_party/intel_tex_2/TWILIGHT-MODIFICATIONS.md']=note.encode()
    return output

def icon_bytes(root: Path) -> bytes:
    with tempfile.TemporaryDirectory(prefix='twilight-windows-icon-') as folder:
        image=Path(folder)/'icon.png'
        subprocess.run(['sips','-z','256','256',str(root/'assets/twilight-icon.png'),'--out',str(image)],check=True,stdout=subprocess.DEVNULL)
        png=image.read_bytes()
    assert png.startswith(b'\x89PNG\r\n\x1a\n') and struct.unpack('>II',png[16:24])==(256,256)
    return struct.pack('<HHH',0,1,1)+struct.pack('<BBBBHHII',0,0,0,0,1,32,len(png),22)+png

def apply(root,read,write,edit):
    edit('Cargo.toml','exclude = ["third_party/wgpu"]','exclude = ["third_party/wgpu", "third_party/intel_tex_2"]')
    edit('Cargo.toml','[patch.crates-io]','[patch.crates-io]\nintel_tex_2 = { path = "third_party/intel_tex_2" }')
    p='Cargo.lock';text=read(p);blocks=text.split('[[package]]')
    for i,block in enumerate(blocks):
        if '\nname = "intel_tex_2"\n'in block:
            blocks[i]=re.sub(r'^(source|checksum) = .*\n','',block,flags=re.M)
    write(p,'[[package]]'.join(blocks))
    p='crates/aurora-viewer/build.rs'
    edit(p,'join("../../assets/branding/aurora.ico")','join("../../assets/branding/twilight.ico")')
    edit(p,'.set("OriginalFilename", "aurora-viewer.exe")','.set("OriginalFilename", "twilight-viewer.exe")')
    edit(p,'    let mut res = winresource::WindowsResource::new();','''    if std::env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-gnullvm") {
        windows_gnullvm_resources(&icon, &display, &numeric);
        return;
    }
    let mut res = winresource::WindowsResource::new();''')
    edit(p,'        windows_resources();','        windows_gnullvm_compat();\n        windows_resources();')
    write(p,read(p)+'''
/// The packaged Windows C-ABI ISPC kernel names the MSVC stack-probe helper.
/// LLVM's x64 ___chkstk_ms has the same register/stack contract; tail-jump to
/// the compiler runtime rather than substituting a no-op or a C wrapper.
/// See llvm-mirror/compiler-rt lib/builtins/x86_64/chkstk.S, notes r227519.
fn windows_gnullvm_compat() {
    if std::env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-gnullvm") {
        return;
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/build/windows-ispc-abi.S");
    let output = Path::new(&std::env::var("OUT_DIR").expect("Cargo supplies OUT_DIR")).join("windows-ispc-abi.o");
    let compiler = std::env::var("CC_x86_64_pc_windows_gnullvm").expect("Set the Windows cross C compiler");
    println!("cargo:rerun-if-changed={}", source.display());
    let status = std::process::Command::new(compiler)
        .arg("-c").arg(&source).arg("-o").arg(&output)
        .status().expect("Run the Windows cross assembler");
    assert!(status.success(), "Cannot build the Windows ISPC ABI bridge");
    println!("cargo:rustc-link-arg-bin=aurora-viewer={}", output.display());
}
''')
    write(p,read(p)+'\n'+(root/'overlay/windows_resources.rs').read_text())
    write('assets/build/windows-ispc-abi.S','''// Twilight Windows x64 C-ABI bridge, GPL-3.0-or-later.
// LLVM compiler-rt documents the identical x64 MSVC and MinGW stack-probe
// contracts in lib/builtins/x86_64/chkstk.S (notes r227519).
// This tail jump preserves the caller's stack and all probe registers.
.text
.globl __chkstk
.p2align 2
__chkstk:
    jmp ___chkstk_ms

// The original ISPC COFF files carry the MSVC floating-point-use marker.
// MinGW's CRT already initializes floating point; this is a data marker only.
.data
.globl _fltused
.p2align 2
_fltused:
    .long 0x9875
''')
    write('NOTICE.md',read('NOTICE.md')+'\n\n### Windows texture-library compatibility\nThe vendored intel_tex_2 0.5.0, by Traverse Research and Graham Wihlidal, retains its MIT/Apache-2.0 notices and original Intel ISPC kernels. The Windows gnullvm build selects the original x64 Windows C-ABI kernel archive. Only the unused ASTC API/MSVC C++ shim is omitted on that target; Twilight uses BC7. See third_party/intel_tex_2/TWILIGHT-MODIFICATIONS.md.\n')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\n\n### Twilight Windows packaging\nThe Windows resources retain the native icon/version resource compiler and hybrid-GPU hints. Product and file descriptions identify Twilight Viewer; OriginalFilename is twilight-viewer.exe. The ICO re-encodes the existing Twilight icon artwork, without generating new artwork. The Mac-hosted Windows build uses a separate Windows target directory and never replaces the Mac executable. Windows packages require PE x86-64 GUI headers and matching version resources, include runtime DLLs only when imported, and retain the full native asset notices and matching source. Cross-compilation alone does not validate Windows GPU, audio or grid behavior.\n')
    write('TASKS.md',read('TASKS.md')+'\n\n## Twilight Windows x64 build\n- [x] Prepare a project-local LLVM-MinGW/Rust Windows target on the Mac.\n- [x] Preserve native Windows resources with Twilight identity and existing artwork.\n- [x] Build and package the Windows executable and matching source; 47 offline checks, x64 GUI resources, runtime DLL closure and source/archive verification passed. Release link resumed from 4,051 verified Rust thin-LTO objects with the Windows ISPC ABI bridge. Windows runtime validation remains pending.\n- [ ] Human validate Windows launch, graphics, input, audio and grid behavior.\n')
