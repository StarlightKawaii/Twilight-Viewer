#!/usr/bin/env python3
"""Package a cross-built Windows viewer; verify bytes without executing it."""
from __future__ import annotations
from pathlib import Path
import argparse,hashlib,json,shutil,subprocess,tarfile,zipfile
import prepare_source
from windows_pe import PE,open_pe
ROOT=Path(__file__).resolve().parents[1]
SYSTEM_DLLS={n+'.dll' for n in '''advapi32 avrt bcrypt bcryptprimitives cabinet cfgmgr32 clbcatq comctl32 comdlg32 credui crypt32 cryptbase cryptsp d2d1 d3d11 d3d12 dbghelp dbgcore dcomp dhcpcsvc dnsapi dinput8 dsound dwmapi dwrite dxcore dxgi gdi32 gdi32full hid imagehlp imm32 iphlpapi kernel32 kernelbase mmdevapi mpr msimg32 msvcrt ncrypt netapi32 normaliz nsi ntdll ntmarta ole32 oleacc oleaut32 opengl32 powrprof propsys psapi rpcrt4 rstrtmgr sechost secur32 setupapi shell32 shcore shlwapi sspicli ucrtbase urlmon user32 userenv usp10 uxtheme version virtdisk win32u windowscodecs winhttp wininet winmm winscard winspool wintrust winusb wlanapi ws2_32 wsock32 wtsapi32'''.split()}
SYSTEM_DLLS.add('winspool.drv')
SYSTEM_DLLS.update({'combase.dll','pdh.dll'})

def sha(path):
    h=hashlib.sha256()
    with path.open('rb')as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
    return h.hexdigest()

def copy(source,dest):
    dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source,dest)

def system_dll(name):
    name=name.lower()
    return name in SYSTEM_DLLS or name.startswith(('api-ms-win-','ext-ms-win-'))

def source_archive(output,version):
    path=output/f'Twilight-Viewer-{version}-source.tar.gz'
    excluded={'.git','target','target-windows','.tools','.build','.scratch','dist','__pycache__','test-output'}
    def keep(info):
        p=Path(info.name)
        return None if any(x in excluded or x.startswith('._')for x in p.parts)or('photo-luts'in p.parts and p.suffix=='.bin')else info
    entries={'LICENSE','README.md','upstream.lock.json','.gitmodules','.gitignore','.github','assets','docs','overlay','tests','tools','upstream'}
    with tarfile.open(path,'w:gz')as archive:
        for p in sorted(ROOT.iterdir()):
            if p.name in entries:archive.add(p,arcname='Twilight-Viewer/'+p.name,filter=keep)
    return path

def main():
    args=argparse.ArgumentParser();args.add_argument('--binary',type=Path,required=True);args.add_argument('--runtime-dir',type=Path,required=True);args.add_argument('--strip-debug-tool',type=Path);options=args.parse_args()
    lock=json.loads((ROOT/'upstream.lock.json').read_text());version=lock['twilight_version'];build=lock['twilight_build']
    files=prepare_source.prepare(ROOT/'upstream');binary=options.binary.resolve(strict=True)
    with open_pe(binary)as pe:identity=pe.identity(version,build)
    output=ROOT/'dist'/version;folder=output/'Twilight Viewer'
    if folder.exists():raise SystemExit('Windows output folder already exists; nothing overwritten')
    folder.mkdir(parents=True);exe=folder/'twilight-viewer.exe';copy(binary,exe)
    if options.strip_debug_tool:
        subprocess.run([str(options.strip_debug_tool.resolve()),'--strip-debug',str(exe)],check=True)
        with open_pe(exe)as pe:
            if pe.identity(version,build)!=identity:raise ValueError('Stripping changed executable identity or imports')
    pending=list(identity['imports']);seen=set();runtime={}
    sdk=options.runtime_dir.resolve().parent
    runtime_dirs=[options.runtime_dir,sdk/'x86_64-w64-mingw32/bin']
    while pending:
        name=pending.pop();key=name.lower()
        if key in seen or system_dll(key):continue
        seen.add(key);candidate=next((p for d in runtime_dirs if d.is_dir() for p in d.iterdir()if p.is_file()and not p.is_symlink()and p.name.lower()==key),None)
        if candidate is None:raise RuntimeError('Required non-system DLL is missing: '+name)
        pe=PE(candidate.read_bytes())
        if pe.machine!=0x8664:raise ValueError('Wrong runtime architecture: '+name)
        copy(candidate,folder/candidate.name);runtime[candidate.name]=sha(candidate);pending.extend(pe.imports())
    source=ROOT/'upstream'
    for name in ['LICENSE','NOTICE.md','THIRD-PARTY-LICENSES.md']:copy(source/name,folder/name)
    copy(ROOT/'README.md',folder/'README.md')
    copy(ROOT/'docs/WINDOWS.md',folder/'START-HERE.md')
    shutil.copytree(ROOT/'docs',folder/'docs',copy_function=shutil.copyfile,ignore=shutil.ignore_patterns('._*'))
    for p in sorted(source.rglob('*')):
        if not p.is_file()or p.is_symlink()or p.name.startswith('._'):continue
        rel=p.relative_to(source)
        if any(x in {'.git','target','.scratch'}for x in rel.parts):continue
        upper=p.name.upper()
        if any(x in upper for x in ['LICENSE','LICENCE','COPYING','NOTICE','COPYRIGHT'])or(upper.startswith('README')and'assets'in rel.parts):copy(p,folder/'upstream-notices'/rel)
    for p in [sdk/'LICENSE.TXT',*(sdk/'x86_64-w64-mingw32/share/mingw32').glob('COPYING*')]:
        if p.is_file()and not p.name.startswith('._'):copy(p,folder/'runtime-notices'/p.name)
    copy(source/'assets/emoji/LICENSE-OFL.txt',folder/'assets/emoji/LICENSE-OFL.txt')
    dictionaries=source/'crates/aurora-viewer/assets/dictionaries'
    copy(dictionaries/'README.md',folder/'assets/dictionaries/README.md')
    for notice in sorted(dictionaries.glob('*/LICENSE.txt')):
        copy(notice,folder/'assets/dictionaries'/(notice.parent.name+'-LICENSE.txt'))
    (folder/'aurora-install.json').write_text(json.dumps({'schema':1,'version':version})+'\n')
    provenance={'version':version,'build':build,'upstream_commit':lock['commit'],'input_sha256':sha(binary),'packaged_sha256':sha(exe),'debug_data_removed':bool(options.strip_debug_tool),'target':'x86_64-pc-windows-gnullvm','cross_compiled_on':'macOS','windows_runtime_tested':False,'github_compute':False,'runtime_dlls':runtime,'identity':identity}
    if not options.strip_debug_tool:assert provenance['input_sha256']==provenance['packaged_sha256']
    link_report=ROOT/'test-output/windows-link-verification.json'
    if link_report.is_file():
        evidence=json.loads(link_report.read_text())
        if evidence['binary_sha256']!=provenance['input_sha256']:raise ValueError('Executable differs from verified release link')
        linked=evidence['linked_source_files']
        changed={p for p in files.keys()|linked.keys()if files.get(p)!=linked.get(p)}
        if changed-{'TASKS.md'}:raise ValueError('Source code changed after the verified release link')
        provenance['documentation_updated_after_link']=sorted(changed)
        provenance['release_link_method']=evidence['method']
        if 'rust_object_count'in evidence:
            provenance['verified_release_objects']=evidence['rust_object_count']
    (folder/'binary-provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
    archive_path=output/f'Twilight-Viewer-{version}-windows-x64.zip'
    with zipfile.ZipFile(archive_path,'w',zipfile.ZIP_DEFLATED)as z:
        for p in sorted(folder.rglob('*')):
            if p.is_file()and not any(x.startswith('._')for x in p.relative_to(folder).parts):z.write(p,'Twilight Viewer/'+p.relative_to(folder).as_posix())
    with zipfile.ZipFile(archive_path)as z:
        assert z.testzip()is None
        assert hashlib.sha256(z.read('Twilight Viewer/twilight-viewer.exe')).hexdigest()==sha(exe)
        assert not any(any(x.startswith('._')for x in Path(n).parts)for n in z.namelist())
    source_path=source_archive(output,version);checked=0
    with tarfile.open(source_path)as tar:
        for member in tar.getmembers():
            if not member.isfile():continue
            rel=Path(member.name).relative_to('Twilight-Viewer');assert hashlib.sha256(tar.extractfile(member).read()).hexdigest()==sha(ROOT/rel),rel;checked+=1
        for rel,h in files.items():assert hashlib.sha256(tar.extractfile('Twilight-Viewer/upstream/'+rel).read()).hexdigest()==h,rel
    hashes={p.name:sha(p)for p in [archive_path,source_path]};(output/'SHA256SUMS-windows.txt').write_text(''.join(h+'  '+p+'\n'for p,h in hashes.items()))
    report={**provenance,'zip_verified':True,'prepared_files_verified':len(files),'source_archive_files_compared':checked,'source_patch_sha256':prepare_source.patch_digest(),'archives':hashes}
    (output/'VERIFICATION-windows.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Verified Windows x64 package:',archive_path)

if __name__=='__main__':main()
