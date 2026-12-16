import assert from 'node:assert/strict'
import {build} from 'esbuild'
import {test} from 'node:test'
const code = await build({entryPoints:['src/library.ts'],format:'esm',bundle:true,write:false})
const {parseLyrics,activeCue,stamp,filterSongs}=await import('data:text/javascript;base64,'+Buffer.from(code.outputFiles[0].contents).toString('base64'))
test('Repeated timestamps, metadata, sort order and millisecond offsets',()=>{
 const rows=parseLyrics('[ar:Studio]\r\n[offset:100]\n[00:04.10][00:09.10]Свет\n[00:01.100]Ночь')
 assert.deepEqual(rows,[{at:1,text:'Ночь'},{at:4,text:'Свет'},{at:9,text:'Свет'}])
 assert.equal(activeCue(rows,0),-1)
 assert.equal(activeCue(rows,4),1)
 assert.equal(activeCue(rows,10),2)
 assert.equal(activeCue(rows,1.3),0)
})
test('Plain text and invalid times stay unsynchronized',()=>{
 assert.deepEqual(parseLyrics('Строка\n[00:62]Другая строка'),[])
 assert.equal(activeCue([],0),-1)
})
test('Centisecond rounding crosses minutes',()=>{
 assert.equal(stamp(59.999),'[01:00.00]')
 assert.equal(stamp(9.25),'[00:09.25]')
 assert.equal(parseLyrics(stamp(6000.1)+'X')[0].at,6000.1)
})
test('Search includes artist, album and title with favorites',()=>{
 const song={artist:'Полюс',title:'Свет',album:'Горы',favorite:true}
 const rows=[song,{...song,favorite:false}]
 assert.deepEqual(filterSongs(rows,'ГОРЫ свет',true),[song])
 assert.equal(filterSongs(rows,'полюс',false).length,2)
 assert.equal(filterSongs(rows,'нет',true).length,0)
})

