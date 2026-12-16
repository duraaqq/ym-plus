import fs from 'node:fs'
import {build} from 'esbuild'
import {compile} from 'svelte/compiler'
const out='build/ym-plus-studio/'
fs.mkdirSync(out,{recursive:true})
const bundle=async name=>(await build({
 entryPoints:['src/'+name+'.ts'],platform:'browser',format:'iife',bundle:true,conditions:['svelte','browser','production'],minify:true,write:false,target:'chrome115',loader:{'.css':'text'},define:{'process.env.NODE_ENV':'"production"'},
 plugins:[{name:'svelte',setup(b){
 b.onLoad({filter:/\.svelte$/},({path})=>{const result=compile(fs.readFileSync(path,'utf8'),{filename:path,generate:'client',dev:false})
 for(const warning of result.warnings)if(!path.includes('node_modules'))console.warn(warning.code,warning.message)
 return {contents:result.js.code,loader:'js'}})
 }}]
})).outputFiles[0].text
const js=await bundle('demo')
fs.writeFileSync('build/YM-Studio.html','<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>YM+ • Студия оформления</title><body style="margin:0;background:#101116"><script>'+js.replaceAll('</script','<\\/script')+'</script></body></html>')
fs.writeFileSync(out+'script.js',await bundle('addon'))
fs.writeFileSync(out+'script.css','/* YM+ Studio UI styles are scoped in a ShadowRoot. */')
const meta=JSON.parse(fs.readFileSync('legacy.json','utf8'))
fs.writeFileSync(out+'metadata.json',JSON.stringify({...meta,description:'Медиатека, обои, шрифты и тексты песен. Ctrl + Shift + E',version:'0.3.0'},null,2))
fs.copyFileSync('NOTICE.txt',out+'NOTICE.txt')
