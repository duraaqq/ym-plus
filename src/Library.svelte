<script lang="ts">
 import {onMount,tick} from 'svelte'
 import {add,all,audioFile,clock,stamp,remove,save,coverData,duration,fromFile,filterSongs,parseLyrics,activeCue,type Track} from './library'
 import {example,examples} from './examples'
 import {sleeve,scenes} from './art'
 import {families,lyrics,glassStyle} from './theme'
 import {AudioLines,Music2,Search,Pencil,Heart,Repeat,Repeat1,Shuffle,Volume2,VolumeX,Trash2,ArrowLeft,ListMusic,FolderPlus,Clock3,Maximize2,Minimize2,FileText,Headphones,Disc3,Play,Pause,SkipBack,SkipForward,Plus,X,Check,Image,Download} from './icons'
 export let t:any
 export let leave:()=>void
 export let live=false
 let rows:Track[]=[],current:Track|undefined,draft:Track|undefined
 let player:HTMLAudioElement,files:HTMLInputElement,picture:HTMLInputElement,words:HTMLInputElement,area:HTMLTextAreaElement
 let list:HTMLDivElement
 let url='',message='',busy='',query='',loading=true,paused=true,fav=false,confirm=false,withWords=true,focus=false,drawer=false,loop=0,mix=false
 let volume=.55,muted=false,seconds=0,cursor=0,token=0,timer:any,disposed=false,unavailable=false,editing=false
 let ready=false
 $: visible=filterSongs(rows,query,fav)
 $: cues=parseLyrics(current?.lyrics||'')
 $: active=activeCue(cues,seconds)
 $: if(list&&withWords&&active>=0)center(active,list)
 $: art=current?.cover||sleeve
 $: scene=t.image||scenes[t.look]
 $: if(player)player.volume=volume
 function tell(m:string){message=m;clearTimeout(timer);timer=setTimeout(()=>message='',4200)}
 function fail(e:any){
   tell(e?.name==='QuotaExceededError'?'Не хватает места для копии трека':e?.name==='ConstraintError'?'Этот трек уже добавлен':e?.message||'Ошибка хранилища')
 }
 async function center(i:number,root:HTMLDivElement){
   await tick()
   const row=root.children[i] as HTMLElement
   if(row)root.scrollTo({top:row.offsetTop-(root.clientHeight-row.offsetHeight)/2,behavior:t.motion?'smooth':'instant'})
 }
 function unload(){
   token++;ready=false
   if(player){player.pause();player.removeAttribute('src');player.load()}
   if(url)URL.revokeObjectURL(url)
   url='';seconds=0;paused=true
 }
 async function choose(track:Track,play=false){
    unload();current=track
    if(list)list.scrollTop=0
    const id=token
    try{
      const data=await audioFile(track.id)
      if(id!==token||disposed)return
      if(!data)throw Error('Файл недоступен. Добавь трек заново.')
      url=URL.createObjectURL(data);player.src=url;ready=true
      if(play)await player.play()
    }catch(e){if(id===token)tell('Не удалось воспроизвести. Проверь формат записи.')}
 }
 function toggle(){if(!player||!current)return;if(!ready){choose(current,true);return}
   if(player.paused)player.play().catch(()=>tell('Не удалось запустить аудио. Проверь формат.'))
   else player.pause()
 }
 function seek(s:number){
    if(ready&&player.readyState&&current){
      player.currentTime=Math.max(0,Math.min(current.seconds,s))
      seconds=player.currentTime
    }
 }
 function advance(dir:number,ended=false){
    if(!current)return
    if(ended&&loop===2){seek(0);player.play().catch(()=>tell('Нажми на воспроизведение'));return}
    const q=visible.some(r=>r.id===current!.id)?visible:rows
    const i=q.findIndex(r=>r.id===current!.id)
    const j=mix&&q.length>1?(i+1+Math.floor(Math.random()*(q.length-1)))%q.length:i+dir
    if(ended&&j>=q.length&&loop===0)return
    choose(q[(j+q.length)%q.length],true)
 }
 async function ingest(items:File[],demo=false){
   if(busy||unavailable)return
   let count=0,skipped=0,first:Track|undefined,why=''
   const n=demo?examples.length:items.length
   for(let i=0;i<n&&!disposed;i++){
     busy='Добавление '+(i+1)+' / '+n
     try{
       let file:File,track:Track
       if(demo){
          if(rows.some(r=>r.source==='demo-'+i))continue
          await new Promise(r=>setTimeout(r,25))
          ;({file,track}=example(i))
       }else{
          file=items[i]
          if(!/\.(mp3|wav|flac|m4a|aac|ogg|opus|webm|oga)$/i.test(file.name))throw Error('формат')
          track=fromFile(file,await duration(file))
       }
       if(disposed)break
       await add(track,file);rows=[...rows,track];count++
       if(!first)first=track
     }catch(e:any){
       skipped++;why=e?.name==='ConstraintError'?'повтор':e?.name==='QuotaExceededError'?'мало места':'формат или доступ'
     }
   }
   if(first){query='';fav=false;await choose(first);drawer=false}
   busy='';tell('Добавлено треков — '+count+(skipped?' · пропущено — '+skipped+' ('+why+')':''))
 }
 async function storeTrack(track:Track){
   await save(track);rows=rows.map(r=>r.id===track.id?track:r)
   if(current?.id===track.id)current=track
 }
 function heart(track:Track){storeTrack({...track,favorite:!track.favorite}).catch(fail)}
 function edit(){
    if(!current)return;draft={...current};confirm=false;cursor=0
    tick().then(()=>area?.setSelectionRange(0,0))
 }
 async function commit(){
    if(!draft||!draft.title.trim()||editing)return
    editing=true
    try{await storeTrack({...draft,title:draft.title.trim(),artist:draft.artist.trim(),album:draft.album.trim()});draft=undefined;tell('Изменения сохранены в медиатеке')}
    catch(e){fail(e)}finally{editing=false}
 }
 async function erase(){
   if(!draft||editing)return
   editing=true
   try{
    const id=draft.id
    await remove(id);rows=rows.filter(r=>r.id!==id)
    if(current?.id===id){unload();current=undefined;if(rows.length)await choose(rows[0])}
    draft=undefined;confirm=false;tell('Копия удалена из медиатеки')
   }catch(e){fail(e)}finally{editing=false}
 }
 async function asset(file:File|undefined,cover:boolean){
   if(!draft||!file)return
   editing=true
   try{
     if(cover){const data=await coverData(file);if(draft)draft.cover=data}
     else{
       if(file.size>300000)throw Error('Текстовый файл слишком большой')
       const text=await file.text()
       if(text.length>100000)throw Error('Максимум 100 000 знаков')
       if(draft)draft.lyrics=text.replace(/\r\n?/g,'\n')
       cursor=0;await tick();area?.setSelectionRange(0,0)
     }
   }catch(e){fail(e)}finally{editing=false}
 }
 function exportLyrics(){
   if(!draft)return
   const a=document.createElement('a')
   a.href=URL.createObjectURL(new Blob([draft.lyrics],{type:'text/plain;charset=utf-8'}))
   a.download=draft.title.replace(/[\\/:*?"<>|]/g,'_')+(parseLyrics(draft.lyrics).length?'.lrc':'.txt')
   a.click();setTimeout(()=>URL.revokeObjectURL(a.href),10000)
 }
 async function mark(){
   if(!draft||!area)return
   const parts=draft.lyrics.split('\n')
   const i=draft.lyrics.slice(0,area.selectionStart).split('\n').length-1
   parts[i]=stamp(player.currentTime||0)+parts[i].replace(/^(?:\[\d+:\d+(?:[.:]\d+)?\])+/,'')
   draft.lyrics=parts.join('\n')
   cursor=Math.min(draft.lyrics.length,parts.slice(0,i+1).join('\n').length+1)
   await tick();area.focus();area.setSelectionRange(cursor,cursor)
 }
 function escape(){if(confirm)confirm=false;else if(draft)draft=undefined;else if(drawer)drawer=false;else if(focus)focus=false;else leave()}
 function key(e:KeyboardEvent){
   if(e.key==='Escape'){e.preventDefault();e.stopImmediatePropagation();escape();return}
   const target=e.composedPath()[0] as HTMLElement
   if(e.code==='Space'&&!draft&&!['INPUT','TEXTAREA','BUTTON'].includes(target?.tagName)){
     e.preventDefault();e.stopImmediatePropagation();toggle()
   }
 }
 onMount(()=>{
  window.addEventListener('keydown',key,true)
   all().then(async r=>{if(disposed)return;rows=r;if(r.length)await choose(r[0])})
     .catch(()=>unavailable=true).finally(()=>loading=false)
   return ()=>{disposed=true;clearTimeout(timer);window.removeEventListener('keydown',key,true);unload()}
 })
</script>
<div class="lib" class:focus class:drawer style:--a={t.accent} style:font-family={families(t.font)}>
 <audio bind:this={player} bind:muted on:timeupdate={()=>seconds=player.currentTime||0} on:play={()=>paused=false} on:pause={()=>paused=true} on:ended={()=>{if(!draft)advance(1,true)}} on:error={()=>{if(ready)tell('Этот аудиоформат недоступен в текущем браузере')}}></audio>
 <input hidden type="file" multiple accept=".mp3,.ogg,.flac,.wav,.m4a,.aac,.opus,.oga,.webm" bind:this={files} on:change={()=>{ingest(Array.from(files.files||[]));files.value=''}}/>
 <input hidden type="file" accept=".jpg,.jpeg,.png,.webp" bind:this={picture} on:change={()=>{asset(picture.files?.[0],true);picture.value=''}}/>
 <input hidden type="file" accept=".txt,.lrc" bind:this={words} on:change={()=>{asset(words.files?.[0],false);words.value=''}}/>
 <div class="libbar">
   <button class="brand" title="К оформлению" on:click={leave}><i><AudioLines/></i>YM+ <span>Студия</span></button>
   <div class="spacer"></div>
   <button class="libmenu" title="Список треков" on:click={()=>drawer=!drawer}><ListMusic/>Треки</button>
   <button class="libback" on:click={leave}><ArrowLeft/>К оформлению</button>
 </div>
 {#if drawer}<button class="scrim" aria-label="Закрыть список" on:click={()=>drawer=false}></button>{/if}
 <div class="rail">
   <div class="libheading"><h2>Медиатека</h2><small>{rows.length}</small><div class="spacer"></div>
     <button title="Добавить аудиофайлы" disabled={!!busy||unavailable||loading} on:click={()=>files.click()}><Plus/></button>
   </div>
   <label class="find"><Search/><input placeholder="Найти трек или альбом" type="search" bind:value={query}/></label>
   <div class="filters"><button class:on={!fav} on:click={()=>fav=false}>Все треки</button><button class:on={fav} on:click={()=>fav=true}><Heart/>Любимые</button></div>
   <div class="tracks">
    {#each visible as track (track.id)}
      <div class="entry" class:now={track.id===current?.id}>
       <button class="song" on:click={()=>{drawer=false;track.id===current?.id?toggle():choose(track,true)}}>
        <div class="minicover" style:background-image={'url("'+(track.cover||sleeve)+'")'}>{#if current?.id===track.id&&!paused}<AudioLines/>{/if}</div>
        <span><strong>{track.title}</strong><small>{track.artist||'Без исполнителя'}</small></span><small>{clock(track.seconds)}</small>
       </button>
       <button class="heart" class:liked={track.favorite} aria-pressed={track.favorite} title="Любимые" on:click={()=>heart(track)}><Heart fill={track.favorite?'currentColor':'none'}/></button>
      </div>
    {:else}
     <p>{loading?'Загрузка…':rows.length?(fav&&!query?'Нажми на сердце рядом с треком.':'Ничего не найдено'):'Пока здесь нет треков'}</p>
    {/each}
   </div>
   <button class="wide" disabled={!!busy||unavailable||loading} on:click={()=>files.click()}><FolderPlus/>Добавить музыку</button>
   <small class="fine">{busy||(live?'Локально в профиле приложения':'Локально в профиле браузера')}</small>
 </div>
 <div class="stage" class:hasTrack={!!current}>
   <div class="wall" style:background-image={t.wallpaper?'url("'+scene+'")':'none'} style:filter={'brightness('+(1-t.dim/100)+') blur('+t.blur+'px)'} style:transform={'scale('+t.zoom/100+')'}></div>
   {#if current}
    <div class="stagehead">
      <span class="overline"><span class="light"></span>{paused?'ЛОКАЛЬНЫЙ ТРЕК':'СЕЙЧАС ИГРАЕТ'}</span>
      <div class="spacer"></div>
      <button title="Текст песни" aria-pressed={withWords} class:on={withWords} on:click={()=>withWords=!withWords}><FileText/>Текст</button>
      <button title="Скрыть или вернуть список" class="expand" on:click={()=>focus=!focus}>{#if focus}<Minimize2/>{:else}<Maximize2/>{/if}</button>
    </div>
    <div class="performance" class:stacked={t.vertical==='Сверху'} class:solo={!withWords} style:--poster={t.poster+'%'}>
      <div class="release">
       <div class="artwork" style:background-image={'url("'+art+'")'} style:border-radius={t.round+'%'}>
         {#if current.source.startsWith('demo-')&&current.cover.startsWith('data:image/svg')}<span>{current.artist}</span>{/if}
       </div>
       <h2 style:font-family={families(t.songFont)} style:font-size={'clamp(18px,'+(t.title+5)+'px,5vw)'}>{current.title}</h2>
       <p>{current.artist||'Без исполнителя'}{current.album?' · '+current.album:''}</p>
       <div class="edits">
         <button title="Редактировать трек" on:click={edit}><Pencil/>Изменить</button>
         <button class:liked={current.favorite} title="В любимые" on:click={()=>heart(current!)}><Heart fill={current.favorite?'currentColor':'none'}/></button>
       </div>
      </div>
      {#if withWords}
       {#if cues.length}
        <div class="timed" bind:this={list}>
         {#each cues as cue,i}
          <button class:lit={active===i} style={lyrics(t,active===i)} style:margin-block={t.gap/2+'px'} on:click={()=>seek(cue.at)}>{cue.text}</button>
         {/each}
        </div>
       {:else if current.lyrics.trim()}
        <div class="staticwords" style={lyrics(t,true)}>{current.lyrics}</div>
       {:else}
        <div class="missing"><FileText/><h2>Добавь текст песни</h2><p>Вставь строки вручную или открой TXT или LRC с отметками времени.</p><button class="wide" on:click={edit}><Plus/>Добавить текст</button></div>
       {/if}
      {/if}
    </div>
    <div class="console" style={t.bar?glassStyle(t):'background:#10141b'}>
      <div class="timeline"><small>{clock(seconds)}</small><input type="range" min="0" max={current.seconds} step=".01" value={seconds} aria-label="Перемотка" on:input={e=>seek(+e.currentTarget.value)} style:--v={(100*seconds/current.seconds)+'%'}/><small>{clock(current.seconds)}</small></div>
      <div class="controls">
       <small class="filetype"><Headphones/>{current.format}</small>
       <div class="keys">
        <button title="Случайный порядок" class:lit={mix} aria-pressed={mix} on:click={()=>mix=!mix}><Shuffle/></button>
        <button title="Предыдущий трек" on:click={()=>advance(-1)}><SkipBack fill="currentColor"/></button>
        <button class="play" title={paused?'Воспроизвести':'Пауза'} on:click={toggle}>{#if paused}<Play fill="currentColor"/>{:else}<Pause fill="currentColor"/>{/if}</button>
        <button title="Следующий трек" on:click={()=>advance(1)}><SkipForward fill="currentColor"/></button>
        <button title={['Повтор выключен','Повтор очереди','Повтор трека'][loop]} class:lit={loop>0} on:click={()=>loop=(loop+1)%3}>{#if loop===2}<Repeat1/>{:else}<Repeat/>{/if}</button>
       </div>
       <div class="vol"><button title="Звук" on:click={()=>muted=!muted}>{#if muted||!volume}<VolumeX/>{:else}<Volume2/>{/if}</button><input type="range" aria-label="Громкость" min="0" max="1" step=".01" bind:value={volume} on:input={()=>muted=false} style:--v={(muted?0:100*volume)+'%'}/></div>
      </div>
    </div>
   {:else}
    <div class="welcome">
     <div class="triptych">{#each [0,2,1] as i}<div style:background-image={'url("'+scenes[i]+'")'}></div>{/each}</div>
     <h2>{unavailable?'Хранилище недоступно':'Твоя музыка'}</h2>
     {#if unavailable}<p>Проверь, разрешено ли этому приложению хранить локальные данные.</p>
     {:else}
      <p>Открой свои записи, добавь обложки и синхронизируй текст с музыкой. Оригиналы останутся без изменений.</p>
      <button class="primary" disabled={loading||!!busy} on:click={()=>files.click()}><Plus/>Добавить аудиофайлы</button>
      <button disabled={loading||!!busy} on:click={()=>ingest([],true)}><Disc3/>{busy||'Попробовать на трёх примерах'}</button>
      <small>MP3 · FLAC · WAV · OGG · M4A</small>
     {/if}
    </div>
   {/if}
 </div>
 {#if draft}
  <div class="editorShade">
   <div role="dialog" aria-modal="true" aria-label="Карточка трека" class="editor">
    <div class="edtop"><h2>Карточка трека</h2><button title="Закрыть без сохранения" on:click={()=>draft=undefined}><X/></button></div>
    <div class="edbody">
     <div class="fields">
      <div class="editpicture">
       <button class="thumb" title="Выбрать обложку" disabled={editing} style:background-image={'url("'+(draft.cover||sleeve)+'")'} on:click={()=>picture.click()}><span><Image/>Обложка</span></button>
       {#if draft.cover}<button class="link" on:click={()=>draft!.cover=''}>Убрать</button>{/if}
      </div>
      <div class="meta">
       <label>Название<input bind:value={draft.title} maxlength="160" placeholder="Название трека"/></label>
       <label>Исполнитель<input bind:value={draft.artist} maxlength="160" placeholder="Имя или группа"/></label>
       <label>Альбом<input bind:value={draft.album} maxlength="160" placeholder="Название альбома"/></label>
      </div>
     </div>
     <div class="lyricsbar"><strong>Текст песни</strong><div class="spacer"></div>
      <button disabled={editing} on:click={()=>words.click()}><FileText/>TXT / LRC</button>
      <button disabled={!draft.lyrics.trim()} on:click={exportLyrics} title="Скачать текст"><Download/></button>
     </div>
     <textarea bind:this={area} bind:value={draft.lyrics} maxlength="100000" aria-label="Текст песни" placeholder="Вставь текст, каждая строка с новой строки" spellcheck="false"></textarea>
     <div class="sync">
      <button title={paused?'Слушать':'Приостановить'} on:click={toggle}>{#if paused}<Play/>{:else}<Pause/>{/if}</button>
      <small>{clock(seconds)}</small>
      <input type="range" min="0" max={draft.seconds} step=".01" value={seconds} aria-label="Позиция в записи" on:input={e=>seek(+e.currentTarget.value)} style:--v={(100*seconds/draft.seconds)+'%'}/>
      <button title="Вставить время в начало выбранной строки" on:click={mark}><Clock3/>Отметить</button>
     </div>
     <p>Поставь курсор на строку и нажми «Отметить» в нужный момент. Курсор перейдёт к следующей строке.</p>
    </div>
    <div class="edbottom">
     {#if confirm}
      <span>Удалить копию из YM+?</span><div class="spacer"></div><button on:click={()=>confirm=false}>Отмена</button><button class="danger" disabled={editing} on:click={erase}>Удалить</button>
     {:else}
      <button title="Удалить копию" class="danger" on:click={()=>confirm=true}><Trash2/></button>
      <div class="spacer"></div>
      <button on:click={()=>draft=undefined}>Отмена</button>
      <button disabled={editing||!draft.title.trim()} class="primary" on:click={commit}><Check/>Сохранить</button>
     {/if}
    </div>
   </div>
  </div>
 {/if}
 {#if message||busy}<div class="toast" role="status">{busy||message}</div>{/if}
</div>
