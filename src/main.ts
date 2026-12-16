import {mount,unmount} from 'svelte'
import Studio from './Studio.svelte'
import css from './studio.css'
export function start(live:boolean){
 const host=document.createElement('div')
 host.id='ymplus-studio'
 host.style.cssText='position:fixed;inset:0;pointer-events:none;z-index:2147483600'
 const root=host.attachShadow({mode:'open'})
 const skin=document.createElement('style'),sheet=document.createElement('style'),fontSheet=document.createElement('style')
 skin.textContent=css+' .studio,.launch{pointer-events:auto}'
 root.append(skin)
 document.head.append(sheet,fontSheet)
 document.body.append(host)
 const instance=mount(Studio,{target:root,props:{live,sheet,fontSheet}})
 return ()=>{unmount(instance);host.remove();sheet.remove();fontSheet.remove()}
}
