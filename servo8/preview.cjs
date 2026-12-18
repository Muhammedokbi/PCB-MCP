const fs=require('node:fs'),{Resvg}=require('./.preview/node_modules/@resvg/resvg-js');
const dir=fs.readFileSync('latest.txt','utf8').trim();
for (let n of ["schematic","pcb"]){
const data=fs.readFileSync(dir+'/'+n+'.svg');
fs.writeFileSync(dir+'/'+n+'.png',new Resvg(data,{font:{defaultFontFamily:"Segoe UI"},fitTo:{mode:"width",value:n=="pcb"?1300:1100}}).render().asPng())
}
