"""Match the existing renderer's math crate; cached feature builds can coexist."""
from pathlib import Path
import subprocess,tempfile
ROOT=Path(__file__).resolve().parents[1]
def preview_libraries():
    target=ROOT/'target/aarch64-apple-darwin/release'
    libs=[p for p in target.rglob('*.rlib') if not p.name.startswith('._')]
    folders={p.parent for p in libs}
    for pattern in ['*.rlib','*.dylib']:
        folders.update(p.parent for p in (ROOT/'target/release').rglob(pattern)if not p.name.startswith('._'))
    render=max((p for p in libs if p.name.startswith('libaurora_render-')),key=lambda p:p.stat().st_mtime_ns)
    with tempfile.TemporaryDirectory(prefix='twilight-math-') as temp:
        temp=Path(temp);source=temp/'probe.rs'
        source.write_text('pub fn probe(m:&aurora_render::preview::Model,v:glam::Vec3){let _:glam::Vec3=m.center+v;}')
        args=[str(ROOT/'.tools/rust/bin/rustc'),'--edition=2024','--crate-type','lib','--target','aarch64-apple-darwin','--emit=metadata','--crate-name','preview_math_probe',str(source),'-o',str(temp/'probe.rmeta'),'--extern',f'aurora_render={render}']
        for folder in sorted(folders):args+=['-L',f'dependency={folder}']
        for glam in sorted((p for p in libs if p.name.startswith('libglam-')),key=lambda p:p.stat().st_mtime_ns,reverse=True):
            result=subprocess.run(args+['--extern',f'glam={glam}'],capture_output=True,text=True)
            if result.returncode==0:return {'aurora_render':str(render),'glam':str(glam)}
    raise RuntimeError('No matching cached math dependency for the preview renderer')

def message_libraries():
    target=ROOT/'target/aarch64-apple-darwin/release'
    libs=[p for p in target.rglob('*.rlib')if not p.name.startswith('._')]
    parent=max((p for p in libs if p.name.startswith('libaurora_msg-')),key=lambda p:p.stat().st_mtime_ns)
    folders={p.parent for p in libs}
    for pat in ['*.rlib','*.dylib']:folders.update(p.parent for p in (ROOT/'target/release').rglob(pat)if not p.name.startswith('._'))
    matched={'aurora_msg':str(parent)}
    with tempfile.TemporaryDirectory(prefix='twilight-wire-') as temp:
        temp=Path(temp)
        for name,probe in [('uuid','pub fn p(m:&aurora_msg::msgs::RezObject,u:uuid::Uuid){let _:uuid::Uuid=m.agent_data.agent_id;let _=u;}'),('glam','pub fn p(m:&aurora_msg::msgs::RezObject,v:glam::Vec3){let _:glam::Vec3=m.rez_data.ray_end+v;}')]:
            source=temp/'probe.rs';source.write_text(probe)
            args=[str(ROOT/'.tools/rust/bin/rustc'),'--edition=2024','--crate-type','lib','--target','aarch64-apple-darwin','--emit=metadata','--crate-name','wire_probe',str(source),'-o',str(temp/'probe.rmeta'),'--extern',f'aurora_msg={parent}']
            for folder in sorted(folders):args+=['-L',f'dependency={folder}']
            for lib in sorted((p for p in libs if p.name.startswith('lib'+name+'-')),key=lambda p:p.stat().st_mtime_ns,reverse=True):
                result=subprocess.run(args+['--extern',f'{name}={lib}'],capture_output=True,text=True)
                if result.returncode==0:matched[name]=str(lib);break
            else:raise RuntimeError('Missing matching wire dependency: '+name)
    return matched
