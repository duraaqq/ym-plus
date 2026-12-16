export type Track = {
  id:string
  title:string
  artist:string
  album:string
  cover:string
  lyrics:string
  favorite:boolean
  added:number
  seconds:number
  format:string
  source:string
}
export type Cue = {at:number,text:string}

export function parseLyrics(raw:string):Cue[]{
  const offsetMs = Number(raw.match(/\[offset:\s*([+-]?\d{1,9})\]/i)?.[1]||0)
  const lines:Cue[]=[]
  for(const s of raw.split(/\r?\n/)){
    const tokens=[...s.matchAll(/\[(\d{1,4}):([0-5]\d)(?:[.:](\d{1,3}))?\]/g)]
    const text=s.replace(/\[[^\]]+\]/g,'').trim()
    if(!text)continue
    for(const m of tokens){
      const ms=(Number(m[1])*60+Number(m[2]))*1000+Number((m[3]||'').padEnd(3,'0'))
      lines.push({at:Math.max(0,ms-offsetMs)/1000,text})
    }
  }
  return lines.sort((a,b)=>a.at-b.at)
}

export function activeCue(lines:Cue[],time:number){
  let low=0,high=lines.length
  while(low<high){
    const mid=(low+high)>>>1
    if(lines[mid].at<=time)low=mid+1
    else high=mid
  }
  return low-1
}
export function clock(n:number){
  if(!Number.isFinite(n)||n<0)n=0
  return Math.floor(n/60)+':'+String(Math.floor(n%60)).padStart(2,'0')
}
export function stamp(n:number){
  const cs=Math.round(Math.max(0,n)*100)
  return '['+clock(cs/100).padStart(5,'0')+'.'+String(cs%100).padStart(2,'0')+']'
}
export function fromFile(file:File,seconds:number):Track{
  const stem=file.name.replace(/\.[^.]+$/,'')
  const parts=stem.split(/\s+[-–—]\s+/)
  const artist=parts.length>1?parts.shift()!:''
  return {id:crypto.randomUUID(),title:parts.join(' — ').trim()||stem,artist,album:'',cover:'',lyrics:'',
    favorite:false,added:Date.now(),seconds,format:file.name.split('.').pop()!.toUpperCase(),source:file.name+'|'+file.size+'|'+file.lastModified}
}
export function filterSongs(rows:Track[],query:string,fav:boolean){
  const words=query.toLowerCase().trim().split(/\s+/)
  return rows.filter(s=>(!fav||s.favorite)&&words.every(w=>[s.title,s.artist,s.album].join(' ').toLowerCase().includes(w)))
}

function openDB():Promise<IDBDatabase>{
  return new Promise((ok,no)=>{
    const req=indexedDB.open('ym-plus-local-audio',1)
    req.onupgradeneeded=()=>{
      const db=req.result
      const tracks=db.createObjectStore('tracks',{keyPath:'id'})
      tracks.createIndex('source','source',{unique:true})
      db.createObjectStore('audio')
    }
    req.onerror=()=>no(req.error)
    req.onsuccess=()=>ok(req.result)
  })
}

async function transaction<T>(write:boolean,fn:(a:IDBObjectStore,b:IDBObjectStore)=>IDBRequest<T>):Promise<T>{
  const db=await openDB()
  try{return await new Promise<T>((resolve,reject)=>{
    const tx=db.transaction(['tracks','audio'],write?'readwrite':'readonly')
    tx.onabort=()=>reject(tx.error)
    try{
      const req=fn(tx.objectStore('tracks'),tx.objectStore('audio'))
      tx.oncomplete=()=>resolve(req.result)
    }catch(e){tx.abort();reject(e)}
  })}finally{db.close()}
}

export const all=async():Promise<Track[]>=> (await transaction<Track[]>(false,a=>a.getAll())).sort((a,b)=>b.added-a.added)
export const audioFile=(id:string)=>transaction<Blob>(false,(_,b)=>b.get(id))
export const add=(track:Track,audio:Blob)=>transaction(true,(a,b)=>{b.add(audio,track.id);return a.add(track)})
export const remove=(id:string)=>transaction(true,(a,b)=>{b.delete(id);return a.delete(id)})
export const save=(track:Track)=>transaction(true,a=>a.put(track))

export function duration(file:File):Promise<number>{
  return new Promise((resolve,reject)=>{
    const a=document.createElement('audio')
    const src=URL.createObjectURL(file)
    const timeout=setTimeout(()=>finish(NaN),15000)
    function finish(n:number){
      clearTimeout(timeout)
      a.onloadedmetadata=a.onerror=null
      a.removeAttribute('src');a.load()
      URL.revokeObjectURL(src)
      if(!Number.isFinite(n)||n<=0)reject(Error('Неподдерживаемая запись'))
      else resolve(n)
    }
    a.onloadedmetadata=()=>finish(a.duration)
    a.onerror=()=>finish(NaN)
    a.preload='metadata'
    a.src=src
  })
}

// Store only a small version of cover art. Audio is kept in a separate object store.
export async function coverData(file:File){
  if(!/\.(png|jpe?g|webp)$/i.test(file.name)||file.size>12*1024*1024)throw Error('Нужен PNG, JPG или WebP до 12 МБ')
  const bitmap=await createImageBitmap(file)
  try{
    const side=Math.min(bitmap.width,bitmap.height)
    const canvas=document.createElement('canvas')
    canvas.width=canvas.height=Math.min(900,side)
    const ctx=canvas.getContext('2d')!
    ctx.drawImage(bitmap,(bitmap.width-side)/2,(bitmap.height-side)/2,side,side,0,0,canvas.width,canvas.height)
    return canvas.toDataURL('image/webp',0.9)
  }finally{bitmap.close()}
}

