// Deterministic panoramas rendered entirely offline.
const colors=[
 ['#071729','#21505e','#70c1ab','#ffd8a1','#327786','#092435','#fffac4'],
 ['#20143e','#6a4781','#dc7588','#ffbb81','#78405b','#1d142f','#ffe0bc'],
 ['#090b16','#192443','#475389','#c3969e','#332f55','#070819','#ece6ff'],
 ['#05171e','#084453','#1897a5','#bee5ca','#13727e','#071e2a','#fbffdf']
]
export function art(i:number,cover=false){
 const [a,b,c,d,e,f,g]=colors[i]
 let seed=147+i*165
 const rand=()=>((seed=seed*16807%2147483647)/2147483647)
 const x=cover?500:355,y=cover?396:480
 let svg='<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1200" viewBox="0 0 1200 1000" preserveAspectRatio="xMidYMid slice"><defs>'+
 '<linearGradient id="sky" x2="0" y2="1"><stop stop-color="'+a+'"/><stop offset=".33" stop-color="'+b+'"/><stop offset=".55" stop-color="'+c+'"/><stop offset=".69" stop-color="'+d+'"/><stop offset="1" stop-color="'+a+'"/></linearGradient>'+
 '<radialGradient id="light"><stop stop-color="'+d+'"/><stop offset="1" stop-color="'+d+'" stop-opacity="0"/></radialGradient>'+
 '<filter id="grain"><feTurbulence baseFrequency=".8" numOctaves="3" stitchTiles="stitch"/></filter></defs><rect width="1200" height="1000" fill="url(#sky)"/>'
 for(let n=0;n<340;n++)svg+='<circle cx="'+~~(rand()*1200)+'" cy="'+~~(rand()*460)+'" r="'+(rand()+.17).toFixed(2)+'" fill="white" opacity="'+rand().toFixed(2)+'"/>'
 svg+='<circle cx="'+x+'" cy="'+y+'" r="400" fill="url(#light)" opacity=".74"/><circle cx="'+x+'" cy="'+y+'" r="'+(cover?139:84)+'" fill="'+g+'"/>'
 for(let j=0;j<7;j++){
   let p='M0 1020'
   const mid=500+Math.sin(j*3)*150
   let h=0
   for(let k=0;k<=1200;k+=3){
     h=h*.94+rand()*11-5.5
     const z=540+j*60-Math.abs(k-mid)*(.22+.03*j)+72*Math.sin(k*.009+j*4)+19*Math.sin(k*.023+j*2)+h
     p+='L'+k+' '+Math.round(z)
   }
   svg+='<path d="'+p+'V1020Z" fill="'+(j<2?e:f)+'" opacity="'+(.25+j*.12)+'"/>'
 }
 svg+='<rect width="100%" height="100%" filter="url(#grain)" opacity=".12" style="mix-blend-mode:screen"/></svg>'
 return 'data:image/svg+xml;base64,'+btoa(svg)
}
export const scenes=colors.map((_,i)=>art(i)), sleeve=art(1,true)

