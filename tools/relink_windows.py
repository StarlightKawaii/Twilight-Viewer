#!/usr/bin/env python3
"""Resume the Windows release link from retained Rust thin-LTO objects.

This narrow recovery path accepts only the recorded ISPC ABI link fix. It
refuses changed viewer sources and checks the compiler's exact object count.
A normal clean build uses build-windows.sh and the same native build script.
"""
from pathlib import Path
import hashlib,json,re,shlex,shutil,subprocess
import prepare_source
from windows_pe import PE

ROOT=Path(__file__).resolve().parents[1]

def digest(path):
    h=hashlib.sha256()
    with path.open('rb')as f:
        for block in iter(lambda:f.read(1024*1024),b''):h.update(block)
    return h.hexdigest()

def main():
    current=prepare_source.prepare(ROOT/'upstream')
    previous=json.loads((ROOT/'.scratch/windows-compiled-source-manifest.json').read_text())['files']
    required={'crates/aurora-viewer/build.rs','assets/build/windows-ispc-abi.S'}
    allowed=required|{'TASKS.md'}
    changed={p for p in current.keys()|previous.keys()if current.get(p)!=previous.get(p)}
    if changed-allowed or not required.issubset(changed):raise ValueError('Unexpected source changes after compilation: '+repr(changed))
    log=ROOT/'test-output/windows-first-link.log'
    line=next(x for x in log.read_text().splitlines()if x.startswith('  = note:  "')and'-nolibc'in x)
    original=shlex.split(line[len('  = note:  '):]);args=[];expected=None
    sdk=ROOT/'.tools/downloads/llvm-mingw-20261117-ucrt-macos-universal'
    compiler=sdk/'bin/x86_64-w64-mingw32-clang';ar=sdk/'bin/llvm-ar'
    if original[0]!=str(compiler):raise ValueError('Unexpected compiler')
    out=Path(original[original.index('-o')+1]).parent
    objects=sorted(p for p in out.glob('*.o')if not p.name.startswith('._'))
    obj_hashes={}
    for p in objects:
        with p.open('rb')as f:
            if f.read(2)!=b'\x64\x86':raise ValueError('Invalid x64 compiler object: '+p.name)
        obj_hashes[p.name]=digest(p)
    work=ROOT/'.scratch/windows-relink';work.mkdir(exist_ok=True)
    std=ROOT/'.tools/rust/lib/rustlib/x86_64-pc-windows-gnullvm/lib'
    libs={};target=ROOT/'target/x86_64-pc-windows-gnullvm/release/build'
    def native_library(name):
        matches=list(target.glob('*/**/'+name))+list(std.glob(name))
        if len(matches)!=1:raise ValueError('Ambiguous or missing library: '+name)
        source=matches[0];dest=work/name;shutil.copyfile(source,dest)
        # Rust has already emitted all upstream Rust code into the thin-LTO
        # objects. Retain only native members, as rustc's link step does.
        members=subprocess.check_output([str(ar),'t',str(dest)],text=True).splitlines()
        remove=[n for n in members if n=='lib.rmeta'or n.endswith(('.rcgu.o','.bytecode.deflate'))]
        if remove:subprocess.run([str(ar),'d',str(dest),*remove],check=True)
        libs[name]={'input_sha256':digest(source),'native_archive_sha256':digest(dest)}
        return str(dest)
    resource=None
    for arg in original[1:]:
        m=re.fullmatch(r'<(\d+) object files omitted>',arg)
        if m:
            expected=int(m[1]);args.extend(map(str,objects));continue
        if '/{lib'in arg:
            names=arg.split('/{',1)[1].removesuffix('}.rlib').split(',')
            args.extend(native_library(n+'.rlib')for n in names);continue
        if arg.startswith('<sysroot>'):
            value=arg.replace('<sysroot>',str(ROOT/'.tools/rust'))
            if '*'in value:
                hits=list(Path(value).parent.glob(Path(value).name))
                if len(hits)!=1:raise ValueError('Ambiguous compiler builtins')
                value=str(hits[0])
            args.append(value);continue
        if arg.endswith('/aurora-viewer_res.o'):
            archive=Path(arg).parent/'libaurora-viewer_res.a';resource=work/'aurora-viewer_res.o'
            data=subprocess.check_output([str(ar),'p',str(archive),'aurora-viewer_res.o'])
            if data[:2]!=b'\x64\x86':raise ValueError('Invalid resource object')
            resource.write_bytes(data);args.append(str(resource));continue
        if '<'in arg or '{'in arg:raise ValueError('Unknown omitted link argument')
        args.append(arg)
    if expected!=len(objects)or resource is None:raise ValueError('Incomplete compiler link inputs')
    bridge=work/'windows-ispc-abi.o'
    subprocess.run([str(compiler),'-c',str(ROOT/'upstream/assets/build/windows-ispc-abi.S'),'-o',str(bridge)],check=True)
    args.append(str(bridge))
    # A response file avoids the host's command-line length limit.
    response=work/'link.rsp';response.write_text(shlex.join(args)+'\n')
    print('Linking',len(objects),'verified release objects; viewer sources unchanged.',flush=True)
    subprocess.run([str(compiler),'@'+str(response)],cwd=ROOT/'upstream',check=True)
    binary=out/'aurora_viewer.exe';lock=json.loads((ROOT/'upstream.lock.json').read_text())
    identity=PE(binary.read_bytes()).identity(lock['twilight_version'],lock['twilight_build'])
    final=ROOT/'target/x86_64-pc-windows-gnullvm/release/aurora-viewer.exe';shutil.copyfile(binary,final)
    report={'version':lock['twilight_version'],'method':'retained Rust thin-LTO release objects, native-only archives, ISPC ABI link bridge','rust_object_count':len(objects),'rust_object_sha256':obj_hashes,'native_archives':libs,'changed_since_rust_compilation':sorted(changed),'bridge_sha256':digest(bridge),'resource_sha256':digest(resource),'binary_sha256':digest(final),'identity':identity,'windows_runtime_tested':False,'source_patch_sha256':prepare_source.patch_digest()}
    report['linked_source_files']=current
    (ROOT/'test-output/windows-link-verification.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Verified Windows viewer:',final,flush=True)

if __name__=='__main__':main()
