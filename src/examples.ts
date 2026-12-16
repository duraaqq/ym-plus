import {art} from './art'
import {stamp,fromFile} from './library'
const sketches=[
 ['За горизонт','Маяк','Свет полосой|На тёплой воде|Солнце уходит|За горизонт|Чайки рисуют|Белые дуги|И наконец-то|Мы слышим прибой'],
 ['Тихий перевал','Север','Над перевалом|Ветер стихает|Первая искра|В тёмном окне|На полпути|К сонным озёрам|Свет фонаря|На рюкзаке'],
 ['Синий час','Спутник','Город плывёт|В синем стекле|Гаснут витрины|Трамвайных улиц|Сквозь провода|Виден рассвет|День начинается|С чистого неба']
]
export const examples=sketches.map(([title,artist,text],i)=>({title,artist,text,i}))
// Three small instrumental studies. Rendered locally, without samples or a network request.
export function example(index:number){
 const {title,artist,text}=examples[index], rate=22050,bar=[3.2,3.8,2.8][index]
 const frames=Math.floor(rate*bar*12)
 const pcm=new Float32Array(frames)
 const chords=[[50,57,62,65,69],[46,53,57,62,65],[53,57,60,64,69],[48,55,60,64,67]]
 const shift=[0,5,-2][index]
 function note(start:number,key:number,duration:number,gain:number,soft=false){
    const freq=440*2**((key+shift-69)/12),off=Math.round(start*rate)
    for(let n=0;n<Math.min(duration*rate,frames-off);n++){
      const t=n/rate,p=t*freq*Math.PI*2
      const env=Math.min(1,t/(soft?.29:.012))*Math.min(1,(duration-t)*4)*Math.exp(-t*(soft?.35:2.1))
      pcm[n+off]+=gain*env*(Math.sin(p)+.22*Math.sin(2.003*p)+.09*Math.sin(3*p))
    }
 }
 for(let i=0;i<12;i++){
   const k=chords[(i+index)%4]
   note(i*bar,k[0]-12,bar,.22,true)
   for(let j=1;j<5;j++)note(i*bar+.04*j,k[j],bar*1.35,.077,true)
   for(let j=0;j<8;j++){
    const step=[2,4,3,1,4,3,2,1][(j+index*2+i%2)%8]
    if((i+j)%5!==0)note((i+j/8)*bar,k[step]+(j%3===0?12:0),1.6,.15)
   }
 }
 const buf=new ArrayBuffer(frames*2+44),view=new DataView(buf)
 function str(at:number,s:string){[...s].forEach((c,i)=>view.setUint8(at+i,c.charCodeAt(0)))}
 str(0,'RIFF');str(8,'WAVEfmt ');str(36,'data')
 for(const [offset,v] of [[4,frames*2+36],[16,16],[24,rate],[28,rate*2],[40,frames*2]])view.setUint32(offset,v,true)
 for(const [offset,v] of [[20,1],[22,1],[32,2],[34,16]])view.setUint16(offset,v,true)
 for(let n=0;n<frames;n++)view.setInt16(44+2*n,Math.tanh(pcm[n])*31500*Math.min(1,(frames-n)/rate/2),true)
 const file=new File([buf],title+'.wav',{type:'audio/wav',lastModified:0})
 const track={...fromFile(file,frames/rate),source:'demo-'+index,title,artist,album:'Этюды • YM+',cover:art([1,0,2][index],true),lyrics:text.split('|').map((s,i)=>stamp(i*bar*1.5)+s).join('\n')}
 return {file,track}
}
