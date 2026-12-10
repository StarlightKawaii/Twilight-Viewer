from pathlib import Path
import sys
p=Path('upstream/crates/aurora-render/src/shaders/env.wgsl')
s=p.read_text()
def body(name,code):
    global s
    i=s.index('{',s.index('fn '+name+'('))
    depth=1;j=i+1
    while depth:
        depth+=(s[j]=='{')-(s[j]=='}');j+=1
    s=s[:i+1]+'\n'+code+'\n'+s[j-1:]
case=sys.argv[1]
if case in ['cover','wet','combined']:
    body('snow_cover_lit','return vec4<f32>(0.0);')
if case in ['wet','combined']:
    for n in ['fs_rain_wet','fs_rain_wet_g','fs_rain_wet_update']:body(n,'return vec4<f32>(0.0);')
if case in ['flakes','combined']:
    for n in ['fs_rain','fs_rain_splash','fs_rain_far']:body(n,'return vec4<f32>(0.0);')
    body('snow_landed','var o: RainOut; o.clip=vec4<f32>(-3.0,-3.0,0.0,1.0);return o;')
if case=='no-texture':
    s=s.replace('u32(frame.snow_cover.w + 0.5)','0u')
if case in ['cloud','combined']:body('fs_station_cloud','return vec4<f32>(0.0);')
p.write_text(s)
