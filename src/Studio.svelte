<script lang="ts">
 import Library from './Library.svelte'
 import {ListMusic} from './icons'
 let library=false
 import { onMount } from 'svelte'
 import {defaults,bounds,families,fonts,fontRule,lyrics,looks,normalize,pack,saved,glassStyle} from './theme'
 import {scenes,sleeve} from './art'
 import {clientCSS} from './client'
 import {AudioLines,Image,Type,Layers,MicVocal,SlidersHorizontal,Undo2,Redo2,Upload,Download,ChevronDown,ChevronUp,RotateCcw,SkipBack,SkipForward,Play,Pause,Check,Plus,X,Settings2,Monitor,Smartphone,PanelTop,Palette,Eye,EyeOff} from './icons'
 export let live=false
 export let sheet:HTMLStyleElement
 export let fontSheet:HTMLStyleElement
 let t:any={...defaults},tab=1,open=!live,compact=false,ready=false,notice='',undo:any[]=[],redo:any[]=[]
 let upload:HTMLInputElement,kind='image',timer:any,saveTimer:any,playing=false,position=3,period:any, loading=false
 const tabs=['Фон','Текст','Шрифт','Стекло','Плеер']
 const icons=[Image,MicVocal,Type,Layers,SlidersHorizontal]
 const lines=['Свет в окне','Город замер','Где-то за рекой','Северное сияние','Разлилось над нами','Я ловлю твой свет','На краю земли','Пока мы здесь']
 const groups=[
 [['dim','Затемнение','%'],['blur','Размытие',' px'],['zoom','Масштаб','%']],
 [['size','Размер',' px'],['weight','Насыщенность','',100],['gap','Интервал',' px'],['inactive','Видимость других строк','%'],['haze','Размытие других строк',' px'],['glow','Свечение','%']],
 [['title','Размер названия',' px']],
 [['glass','Затемнение стекла','%'],['frost','Размытие фона',' px'],['radius','Скругление',' px'],['sheen','Блик','%']],
 [['poster','Ширина обложки','%'],['round','Скругление обложки','%']]
 ]
 const presets:any={'Фокус':{size:40,weight:700,inactive:40,haze:1,center:false,glow:12,lyricFont:0},'Кино':{size:36,weight:400,inactive:15,haze:3,center:true,glow:0,lyricFont:2},'Неон':{size:44,weight:800,inactive:32,haze:0,center:true,glow:100,ink:'#a7ffdc'},'Чёткий':{size:32,weight:600,inactive:74,haze:0,center:false,glow:0,ink:'#ffffff'}}
 function toast(msg:string){notice=msg;clearTimeout(timer);timer=setTimeout(()=>notice='',3200)}
 let last='',stamp=0
 function set(p:any,key=''){
   if(!ready)return
   if(!key||key!==last||Date.now()-stamp>500)undo=[...undo.slice(-17),t]
   last=key;stamp=Date.now();redo=[];t={...t,...p}
 }
 function back(forward=false){
   let a=forward?redo:undo
   if(!a.length)return
   if(forward){undo=[...undo,t];redo=a.slice(0,-1)}else{redo=[...redo,t];undo=a.slice(0,-1)}
   t=a[a.length-1];last=''
 }
 function select(k:string){kind=k;upload.accept=k==='image'?'.png,.jpg,.jpeg,.webp,.gif':k==='face'?'.woff,.woff2,.ttf,.otf':'.ymtheme,.json';upload.value='';upload.click()}
 async function load(){
   const f=upload.files?.[0];if(!f)return
   const target=kind
   loading=true
   try{
    if(f.size>(target==='theme'?36000000:12582912))throw Error('Файл слишком большой')
    if(target==='theme'){set(normalize(JSON.parse(await f.text())));toast('Тема загружена');return}
    const ext=f.name.toLowerCase().split('.').pop()||''
    const type=(target==='image'?'image/':'font/')+(ext==='jpg'?'jpeg':ext)
    const data=await new Promise<string>((ok,no)=>{const r=new FileReader();r.onload=()=>ok(String(r.result));r.onerror=no;r.readAsDataURL(f.slice(0,f.size,type))})
    normalize(pack({...t,[target]:data}))
    if(target==='image'){const img=new window.Image();img.src=data;await img.decode();set({image:data,wallpaper:true})}
    else{await new FontFace('Check',await f.arrayBuffer()).load();set({face:data,lyricFont:7});toast('Шрифт применён к тексту песни')}
   }catch(e){toast('Не удалось открыть файл. Проверь формат и размер.')}finally{loading=false}
 }
 function download(){
   const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([JSON.stringify(pack(t))],{type:'application/json'}));a.download='YM-Studio.ymtheme';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000)
 }
 function advance(n:number){position=(position+n+lines.length)%lines.length}
 function key(e:KeyboardEvent){
   if(library)return
   if(e.ctrlKey&&e.shiftKey&&e.code==='KeyE'){if(live)open=!open;else compact=!compact;e.preventDefault();e.stopPropagation()}
   else if(live&&open&&e.key==='Escape'){open=false;e.stopPropagation()}
 }
 onMount(()=>{
   let active=true
   window.addEventListener('keydown',key,true)
   saved().then(v=>{if(active)t=v}).catch(()=>toast('Нет доступа к хранилищу. Используй экспорт')).finally(()=>{if(active)ready=true})
   period=setInterval(()=>{if(playing&&!document.hidden)advance(1)},3200)
   return ()=>{active=false;window.removeEventListener('keydown',key,true);clearInterval(period);clearTimeout(timer);clearTimeout(saveTimer)}
 })
 let status='Загрузка…'
 function apply(value:any){
   fontSheet.textContent=fontRule(value)
   if(live)sheet.textContent=clientCSS(value)
   clearTimeout(saveTimer);status='Сохраняю…'
   saveTimer=setTimeout(()=>saved(value).then(()=>status='Сохранено').catch(()=>status='Нужен экспорт'),260)
 }
 $: if(ready)apply(t)
 $: scene=t.image||scenes[t.look]
 $: layout=t.vertical==='Авто'?'auto':t.vertical==='Сверху'?'column':'row'
</script>
{#if live && !open}
 <button class="launch" on:click={()=>open=true} title="YM+ • Ctrl + Shift + E"><AudioLines size={17}/> YM+</button>
{/if}
{#if library}
<Library {t} {live} leave={()=>library=false}/>
{:else if open}
<div class="studio" class:live class:compact style:--accent={t.accent}>
 <input hidden type="file" bind:this={upload} on:change={load}/>
 <header>
  <div class="brand"><i><AudioLines size={22} strokeWidth={2.6}/></i> YM+ <span>Студия</span></div>
  <button class="openLibrary" title="Медиатека" on:click={()=>{playing=false;library=true}}><ListMusic/><span>Медиатека</span></button>
  <div class="spacer"></div><small class="status">{status}</small>
  <button title="Отменить" disabled={!undo.length} on:click={()=>back()}><Undo2/></button>
  <button title="Повторить" disabled={!redo.length} on:click={()=>back(true)}><Redo2/></button>
  <b></b>
  <button title="Импорт темы" on:click={()=>select('theme')}><Upload/></button>
  <button title="Экспорт темы" class="primary" on:click={download}><Download/><span>Экспорт</span></button>
  {#if live}<button title="Закрыть" on:click={()=>open=false}><X/></button>{/if}
 </header>
 {#if !live}
  <section class="canvas" class:plain={!t.enabled} style:font-family={families(t.font)}>
   {#if t.wallpaper&&t.enabled}<div class="scene" style:background-image={'url("'+scene+'")'} style:filter={'brightness('+(1-t.dim/100)+') blur('+t.blur+'px)'} style:transform={'scale('+t.zoom/100+')'}></div>{/if}
   <div class="vignette"></div>
   <div class="label"><span></span> ПРЕДПРОСМОТР</div>
   <button class="collapse" title={compact?'Открыть редактор':'Скрыть редактор'} on:click={()=>compact=!compact}>{#if compact}<Settings2/> Настроить{:else}<Eye/> Скрыть панель{/if}</button>
   <div class={'duet '+layout} style:--poster={t.poster+'%'} style:--gap={t.gap+'px'}>
    <button class="album" title="Оформление плеера" on:click={()=>{compact=false;tab=4}}>
     <div class="cover" style:background-image={'url("'+sleeve+'")'} style:border-radius={t.round+'%'}><div>П О Л Ю С</div></div>
     <strong style:font-size={t.title+'px'} style:font-family={families(t.songFont)}>Северное сияние</strong>
     <small>Полюс</small>
    </button>
    <div class="verses" aria-label="Пример текста песни">
     {#each [-2,-1,0,1,2] as d}
      <button style={lyrics(t,d===0)} on:click={()=>advance(d)}>{lines[(position+d+lines.length)%lines.length]}</button>
     {/each}
    </div>
   </div>
   <div class="transport" style={t.bar&&t.enabled?glassStyle(t):'background:#14171c;border-radius:12px'}>
    <button title="Предыдущая строка" on:click={()=>advance(-1)}><SkipBack fill="currentColor"/></button>
    <button class="play" title="Анимация текста без звука" on:click={()=>playing=!playing}>{#if playing}<Pause fill="currentColor"/>{:else}<Play fill="currentColor"/>{/if}</button>
    <button title="Следующая строка" on:click={()=>advance(1)}><SkipForward fill="currentColor"/></button>
    <input type="range" min="0" max={lines.length-1} aria-label="Строка" bind:value={position} style:--v={(position/(lines.length-1)*100)+'%'}/>
    <small>Строка {position+1} / {lines.length}</small>
   </div>
  </section>
 {/if}
 {#if !compact||live}
 <aside>
  <nav>{#each tabs as name,i}<button class:selected={tab===i} on:click={()=>tab=i}><svelte:component this={icons[i]} size={20}/>{name}</button>{/each}</nav>
  <main>
   <div class="heading"><h2>{['Обои','Текст песни','Типографика','Liquid Glass','Проигрыватель'][tab]}</h2>
   {#if live}<button title="Включить или выключить тему" on:click={()=>set({enabled:!t.enabled})}>{#if t.enabled}<Eye/>{:else}<EyeOff/>{/if}</button>{/if}</div>
   {#if !t.enabled}<button class="wide" on:click={()=>set({enabled:true})}>Включить оформление</button>{/if}
   {#if tab===0}
    <div class="thumbs">{#each looks as name,i}<button class:choice={!t.image&&i===t.look} style:background-image={'linear-gradient(transparent,#0007),url("'+scenes[i]+'")'} on:click={()=>set({look:i,image:'',wallpaper:true})}>{name}</button>{/each}</div>
    <button class="wide" on:click={()=>select('image')}><Plus/> {t.image?'Заменить обои':'Загрузить обои'}</button>
    <p>PNG, JPG, WebP или GIF до 12 МБ</p>
   {:else if tab===1}
    <div class="chips">{#each Object.keys(presets) as name}<button class:chosen={Object.entries(presets[name]).every(([k,v])=>t[k]===v)} on:click={()=>set({...presets[name],ink:presets[name].ink||'#ffffff'})}>{name}</button>{/each}</div>
    <div class="pair"><span>Цвет текста</span><label class="picker">{t.ink.toUpperCase()}<input aria-label="Цвет текста" type="color" value={t.ink} on:input={e=>set({ink:e.currentTarget.value},'ink')}/></label></div>
   {:else if tab===2}
    {#each [['font','Интерфейс'],['songFont','Название трека'],['lyricFont','Текст песни']] as row}
      <label class="pair">{row[1]}<select value={t[row[0]]} on:change={e=>set({[row[0]]:+e.currentTarget.value})}>{#each fonts as name,i}{#if i!==7||t.face}<option value={i}>{name}</option>{/if}{/each}</select></label>
    {/each}
    <button class="wide" on:click={()=>select('face')}><Plus/> {t.face?'Заменить шрифт':'Загрузить шрифт'}</button>
    <p>TTF, OTF, WOFF или WOFF2 до 12 МБ</p>
   {:else if tab===3}
    <div class="chips">{#each ['Матовый','Лёд','Дымка'] as name,i}<button on:click={()=>set({...([{glass:38,frost:35,sheen:15},{glass:15,frost:9,sheen:91},{glass:72,frost:20,sheen:30}][i]),flat:false,bar:true})}>{name}</button>{/each}</div>
    <p>Имитация стекла с размытием и бликом.</p>
   {:else}
    <p>Положение обложки при открытом тексте песни. В режиме «Авто» на вертикальном экране обложка будет сверху.</p>
    <div class="chips">{#each ['Авто','Сверху','Сбоку'] as opt}<button class:chosen={t.vertical===opt} on:click={()=>set({vertical:opt})}>{opt}</button>{/each}</div>
    <label class="pair">Акцент<input type="color" aria-label="Акцент" value={t.accent} on:input={e=>set({accent:e.currentTarget.value},'accent')}/></label>
   {/if}
   {#each groups[tab] as [k,name,unit,step]}
    <label class="range"><span>{name}<output>{t[k]}{unit}</output></span>
     <input type="range" min={bounds[k][0]} max={bounds[k][1]} step={step||1} value={t[k]} on:input={e=>set({[k]:+e.currentTarget.value},k)} style:--v={(t[k]-bounds[k][0])/(bounds[k][1]-bounds[k][0])*100+'%'}/>
    </label>
   {/each}
   {#each ([ [['wallpaper','Показывать фон']], [['center','По центру'],['motion','Плавная смена строк']], [], [['bar','Панель плеера'],...(live?[['sidebar','Боковая панель']]:[]),['flat','Непрозрачный режим']], [] ])[tab] as [k,name]}
    <button class="pair toggle" role="switch" aria-checked={t[k]} on:click={()=>set({[k]:!t[k]})}>{name}<i></i></button>
   {/each}
  </main>
  <footer><button on:click={()=>{set({...defaults});toast('Настройки сброшены. Можно отменить')}}><RotateCcw/> Сбросить тему</button>{#if live}<button on:click={()=>library=true}><ListMusic/>Медиатека</button>{:else}<small>YM+  0.3</small>{/if}</footer>
 </aside>
 {/if}
 {#if notice||loading}<div class="toast" role="status">{loading?'Загрузка…':notice}</div>{/if}
</div>
{/if}
