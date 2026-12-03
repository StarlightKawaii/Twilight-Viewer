"""Link the real cross-build resource helper and inspect the resulting PE."""
from pathlib import Path
import importlib.util,json,os,subprocess,sys,tempfile,unittest
ROOT=Path(__file__).resolve().parents[1]

class WindowsResourcesTests(unittest.TestCase):
    def test_direct_coff_link_keeps_real_icon_and_version(self):
        sdk=ROOT/'.tools/downloads/llvm-mingw-20261117-ucrt-macos-universal/bin'
        rustc=ROOT/'.tools/rust/bin/rustc'
        if sys.platform!='darwin'or not rustc.exists()or not(sdk/'llvm-windres').exists():
            self.skipTest('Mac-hosted Windows cross compiler required')
        lock=json.loads((ROOT/'upstream.lock.json').read_text());version=lock['twilight_version'];numeric=version.split('-')[0]+'.'+str(lock['twilight_build'])
        spec=importlib.util.spec_from_file_location('resource_test_pe',ROOT/'tools/windows_pe.py');pe=importlib.util.module_from_spec(spec);spec.loader.exec_module(pe)
        with tempfile.TemporaryDirectory(prefix='windows resource ',dir=ROOT/'.scratch')as temp:
            out=Path(temp);source=out/'build.rs'
            source.write_text('use std::path::Path;\n'+(ROOT/'overlay/windows_resources.rs').read_text()+'\nfn main(){windows_gnullvm_resources(Path::new('+json.dumps(str(ROOT/'upstream/assets/branding/twilight.ico'),ensure_ascii=False)+'),'+json.dumps(version)+','+json.dumps(numeric)+');}\n')
            def run(args,**kw):
                result=subprocess.run(list(map(str,args)),capture_output=True,text=True,**kw)
                self.assertEqual(result.returncode,0,result.stdout+result.stderr)
            builder=out/'builder';run([rustc,'--edition=2024',source,'-o',builder])
            run([builder],env=dict(os.environ,OUT_DIR=str(out),WINDRES=str(sdk/'llvm-windres')))
            c=out/'probe.c';c.write_text('int twilight_probe_entry(void){return 0;}\n');exe=out/'probe.exe'
            run([sdk/'x86_64-w64-mingw32-clang','-nostdlib','-static',c,out/'twilight_resources.obj','-Wl,--gc-sections','-Wl,--entry=twilight_probe_entry','-Wl,--subsystem,windows','-o',exe])
            with pe.open_pe(exe)as image:identity=image.identity(version,lock['twilight_build'])
            self.assertTrue(identity['icon_resource_verified']and identity['version_resource_verified'])
            self.assertTrue((out/'twilight_resources.obj').read_bytes().startswith(b'\x64\x86'))
