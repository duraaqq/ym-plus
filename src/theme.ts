export const looks = ['Север','Сумерки','Затмение','Волна']
export const fonts = ['Segoe UI','Arial','Georgia','Trebuchet MS','Verdana','Consolas','Impact','Свой шрифт']
export const defaults = {
  look:0,dim:29, blur:0, zoom:100, image:'', face:'', font:0, lyricFont:0,
  size:40, weight:700, gap:16, inactive:40, haze:1, glow:12, center:false,
  ink:'#ffffff', accent:'#b4f7d8', glass:43, frost:24, radius:26, sheen:34,
  enabled:true, sidebar:true, bar:true, round:10, motion:true, vertical:'Авто',
  poster:30, title:18, songFont:0, wallpaper:true, flat:false
}
export type Theme=typeof defaults
export const bounds:Record<string,number[]>={look:[0,3],dim:[0,90],blur:[0,55],zoom:[100,200],font:[0,7],lyricFont:[0,7],songFont:[0,7],size:[16,74],weight:[300,900],gap:[0,40],inactive:[5,100],haze:[0,7],glow:[0,100],glass:[0,98],frost:[0,55],radius:[0,50],sheen:[0,100],round:[0,50],poster:[14,46],title:[12,32]}
export const families=(n:number)=>n===7?'"YMStudioLocal",sans-serif':'"'+fonts[n]+'",sans-serif'
export function normalize(raw:any):Theme{
 if(!raw||raw.format!=='ymplus-1'||typeof raw.theme!=='object'||!raw.theme)throw Error('Это не тема YM+')
 const t:any={...defaults}
 for(const [k,v] of Object.entries(defaults)){
   const x=raw.theme[k];if(x===undefined)continue
   let ok=typeof x===typeof v
   if(typeof v==='number')ok=Number.isInteger(x)&&x>=bounds[k][0]&&x<=bounds[k][1]
   if(k==='image'||k==='face')ok=typeof x==='string'&&(!x||x.length<18000000&&(k==='image'?/^data:image\/(png|jpeg|webp|gif);base64,[A-Za-z0-9+/]+={0,2}$/:/^data:font\/(ttf|otf|woff2?);base64,[A-Za-z0-9+/]+={0,2}$/).test(x))
   if(k==='ink'||k==='accent')ok=typeof x==='string'&&/^#[a-fA-F0-9]{6}$/.test(x)
   if(k==='vertical')ok=['Авто','Сверху','Сбоку'].includes(x)
   if(!ok)throw Error('Неверное значение в теме: '+k)
   t[k]=x
 }
 return t
}
export const pack=(theme:Theme)=>({format:'ymplus-1',theme})
export async function saved(value?:Theme){
 const db=await new Promise<IDBDatabase>((resolve,reject)=>{
  const req=indexedDB.open('ym-plus-studio-1',1)
  req.onupgradeneeded=()=>req.result.createObjectStore('editor')
  req.onsuccess=()=>resolve(req.result)
  req.onerror=()=>reject(req.error)
 })
 try{return await new Promise<Theme>((resolve,reject)=>{
  const tx=db.transaction('editor',value?'readwrite':'readonly')
  const s=tx.objectStore('editor'),q=value?s.put(pack(value),'active'):s.get('active')
  tx.oncomplete=()=>{try{resolve(value||(q.result?normalize(q.result):{...defaults}))}catch(e){reject(e)}}
  tx.onabort=()=>reject(tx.error)
 })}finally{db.close()}
}
export const fontRule=(t:Theme)=>t.face?'@font-face{font-family:YMStudioLocal;src:url("'+t.face+'")}':''
export function glassStyle(t:Theme){
 if(t.flat)return 'background:#15171d!important;box-shadow:none!important;border-radius:'+t.radius+'px!important;backdrop-filter:none!important;'
 return 'background:linear-gradient(125deg,#ffffff12,transparent 55%,#ffffff08),rgba(8,12,20,'+t.glass/100+')!important;backdrop-filter:blur('+t.frost+'px) saturate(155%)!important;border-radius:'+t.radius+'px!important;box-shadow:inset 0 1px 1px rgb(255 255 255 / '+t.sheen+'%), inset 0 0 0 1px #ffffff18,0 12px 40px #0002!important;'
}
export function lyrics(t:Theme,active:boolean){
 return 'font-family:'+families(t.lyricFont)+'!important;font-size:clamp(16px,min('+t.size+'px,6.6vw),74px)!important;font-weight:'+t.weight+'!important;line-height:1.16!important;text-align:'+(t.center?'center':'left')+'!important;color:'+t.ink+'!important;opacity:'+(active?1:t.inactive/100)+'!important;filter:blur('+(active?0:t.haze)+'px)!important;text-shadow:0 0 26px rgb(255 255 255 / '+(active?t.glow:0)+'%)!important;transition:'+(t.motion?'opacity .38s,filter .38s,color .38s':'none')+'!important;'
}
