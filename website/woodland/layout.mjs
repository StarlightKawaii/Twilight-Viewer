import sharp from 'sharp';
import {mkdir} from 'node:fs/promises';
const assets = 'website/woodland';
const plate = assets + '/source/cottage-weather.png';
const {width, height} = await sharp(plate).metadata();
const halfW = Math.floor(width / 2), halfH = Math.floor(height / 2);
const W=1672, H=941;
const reference='inputs/main-menu.webp';
const bar=await sharp(reference).extract({left:0,top:0,width:W,height:58}).png().toBuffer();
const tools=await sharp(reference).extract({left:0,top:873,width:W,height:H-873}).png().toBuffer();
async function round(image, radius) {
  const {data,info}=await sharp(image).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  for(let y=0;y<info.height;y++)for(let x=0;x<info.width;x++){
    const dx=Math.max(radius-x-0.5,x+0.5-info.width+radius,0);
    const dy=Math.max(radius-y-0.5,y+0.5-info.height+radius,0);
    data[(y*info.width+x)*4+3]=Math.round(255*Math.max(0,Math.min(1,radius+0.5-Math.hypot(dx,dy))));
  }
  return sharp(data,{raw:{width:info.width,height:info.height,channels:4}}).png().toBuffer();
}
const map=await round(await sharp(reference).extract({left:1464,top:60,width:202,height:202}).png().toBuffer(),101);
const region={setup:[11,91,697,425],city:[11,58,697,550],manual:[11,58,697,550]};
const names={setup:[1,0],city:[0,0],snow:[1,0],observer:[0,0],rain:[0,1],night:[1,1],manual:[0,1]};
await mkdir(assets+'/photos',{recursive:true});
for(const [mode,[col,row]] of Object.entries(names)){
  const base=await sharp(plate).extract({left:col*halfW+2,top:row*halfH+2,width:halfW-4,height:halfH-4}).resize(W,H,{fit:'fill'}).png().toBuffer();
  const layers=[{input:bar,left:0,top:0},{input:tools,left:0,top:873},{input:map,left:1464,top:60}];
  if(region[mode]){
    const [left,top,width,height]=region[mode];
    const original='inputs/'+mode+'.png';
    const meta=await sharp(original).metadata();
    if(meta.width!==1024||![653,654].includes(meta.height))throw new Error('Unexpected control capture dimensions for '+mode);
    const panel=await sharp(original).extract({left,top,width,height}).png().toBuffer();
    layers.push({input:await round(panel,10),left:Math.floor((W-width)/2)+10,top:Math.floor((H-height)/2)-3});
  }
  await sharp(base).composite(layers).webp({quality:93,effort:5}).toFile(assets+'/photos/'+mode+'.webp');
}
