const {chromium} = require(process.env.PW);
const fs=require("node:fs"),path=require("node:path"),http=require("node:http");
const backend=process.argv[2], folder=path.join(__dirname,backend);
const server=http.createServer((req,res)=>{
 let p=new URL(req.url,'http://localhost').pathname;
 if(p==='/'){res.setHeader("Content-Type","text/html");return res.end('<body style="margin:0"><script type=module>import init from "./radial_gradient.js";init()</script>')}
 let asset=p.startsWith('/assets/');
 if(!asset&&!['/radial_gradient_bg.wasm','/radial_gradient.js'].includes(p)&&!p.startsWith('/snippets/'))return res.writeHead(404).end();
 let root=asset?path.resolve('assets'):folder;
 let name=path.resolve(root,p.slice(asset?8:1));
 if(!name.startsWith(root+'/')||!fs.existsSync(name)||!fs.statSync(name).isFile())return res.writeHead(404).end();
 res.setHeader('content-type',name.endsWith('.wasm')?'application/wasm':name.endsWith('.js')?'text/javascript':'application/octet-stream');
 fs.createReadStream(name).pipe(res);
});
server.listen(0,'127.0.0.1',async()=>{
 const log=[];let browser;
 try {
 browser=await chromium.launch({headless:true,args:['--enable-gpu','--use-angle=metal','--enable-features=WebGPU']});
 let page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:1});
 page.on('response',res=>{if(res.status()===404)log.push('404 '+new URL(res.url()).pathname)});
 page.on('console',m=>{let s=m.type()+' '+m.text();log.push(s);if(/error|adapter|switching|failed/i.test(s)) console.log(s.slice(0,320))});
 page.on('pageerror',e=>{log.push('exception '+e);console.log(String(e).slice(0,400))});
 await page.addInitScript(()=>{
    window.ctxs=[];
    if(navigator.gpu){
     const request=navigator.gpu.requestAdapter.bind(navigator.gpu);
     navigator.gpu.requestAdapter=async (...args)=>{
       const adapter=await request(...args);
       if(adapter?.info){
        let {vendor,architecture,device,description,isFallbackAdapter}=adapter.info;
        window.gpuInfo={vendor,architecture,device,description,isFallbackAdapter};
       }
       return adapter;
     };
    }
    const get=HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext=function(...a){
      const ctx=get.apply(this,a);
      if(ctx&&['webgl2','webgpu'].includes(a[0])){
       let name=a[0];
       if(name==='webgl2'){let ext=ctx.getExtension('WEBGL_debug_renderer_info');if(ext)name+=' '+ctx.getParameter(ext.UNMASKED_RENDERER_WEBGL)}
       window.ctxs.push(name)
      }
      return ctx;
    }
 });
 await page.goto('http://127.0.0.1:'+server.address().port+'/');
 await page.waitForFunction(()=>window.ctxs.length>0,undefined,{timeout:90000});
 await page.waitForTimeout(3000);
 const info=await page.evaluate(()=>({contexts:window.ctxs,browser:navigator.userAgent,adapter:window.gpuInfo}));
 console.log(info);
 fs.writeFileSync(path.join(folder,'browser.json'),JSON.stringify(info,null,2));
 await page.locator("canvas").first().click({position:{x:10,y:10},timeout:15000});
 const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))));
 const assert=require('node:assert/strict');
 const settle=async()=>{await frames();await page.waitForTimeout(300);await frames()};
 const snap=async label=>{
  await settle();
  const png=await page.screenshot({path:path.join(folder,label+'.png')});
  const result=await page.evaluate(async ({label,b64})=>{
   const img=new Image();img.src='data:image/png;base64,'+b64;await img.decode();
   const c=document.createElement('canvas');c.width=img.width;c.height=img.height;
   const ctx=c.getContext('2d');ctx.drawImage(img,0,0);
   const p=ctx.getImageData(0,0,c.width,c.height).data;
   const bg=4*(20*c.width+20);
   const ink=(i)=>p[i]!=p[bg+0]||p[i+1]!=p[bg+1]||p[i+2]!=p[bg+2];
   const diff=(a,b,i)=>a[i]!=b[i]||a[i+1]!=b[i+1]||a[i+2]!=b[i+2]||a[i+3]!=b[i+3];
   if(label==='initial'){
    window.first=p;window.last=p; window.boxes=[];
    for(const x of [432,848]){
     let start=-1;
     for(let y=0;y<720;y++){
      if(ink(4*(y*c.width+x))){if(start<0) start=y;continue}
      if(start>=0&&y-start>=150){
       let mid=Math.floor((y+start)/2),l=x,r=x;
       while(l>0&&ink(4*(mid*c.width+l-1)))l--;
       while(r<c.width&&ink(4*(mid*c.width+r)))r++;
       window.boxes.push([l,start,r,y]);
      }
      start=-1;
     }
    }
   }
   const cells=window.boxes.map(([l,t,r,b])=>{
    let best=-1,sx=0,sy=0,ties=0,change=0,mask=0;
    for(let y=t;y<b;y++)for(let x=l;x<r;x++){
     const i=4*(y*c.width+x),val=p[i]+p[i+1]+p[i+2];
     if(val>best){best=val;sx=0;sy=0;ties=0} if(val===best){sx+=x+0.5;sy+=y+0.5;ties++}
     if(diff(p,window.last,i))change++;
     const wasInk=window.first[i]!=p[bg+0]||window.first[i+1]!=p[bg+1]||window.first[i+2]!=p[bg+2];
     if(ink(i)!=wasInk)mask++;
    }
    return {center:[(l+r)/2,(t+b)/2],size:[r-l,b-t],peak:[sx/ties,sy/ties],ties,best,change,mask}
   });
   let delta=0;
   for(let i=0;i<p.length;i+=4)if(diff(p,window.first,i))delta++;
   window.last=p;
   return {label,cells,delta};
  },{label,b64:png.toString('base64')});
  console.log(JSON.stringify(result));
  return result;
 };
 const first=await snap('initial');
 assert.equal(first.cells.length,4);
 const drag=async (idx,dx,dy)=>{
  const [x,y]=first.cells[idx].center;
  await page.mouse.move(x,y);await page.mouse.down();await frames();
  await page.mouse.move(x+dx,y+dy,{steps:8});await settle();await page.mouse.up();
  return [x+dx,y+dy]
 };
 const a=await drag(2,-56,-40);
 const circle=await snap('circle');
 const b=await drag(3,88,-32);
 const both=await snap('both');
 await page.keyboard.down('r'); await frames(); await page.keyboard.up('r');
 const reset=await snap('reset');
 const series=[first,circle,both,reset];
 fs.writeFileSync(path.join(folder,'results.json'),JSON.stringify(series,null,2));
 for(const state of series){
  state.cells.forEach(({center,size,peak,change,mask,best},i)=>{
   const want = (state===circle||state===both)&&i===2?a:state===both&&i===3?b:center;
   assert.deepEqual(size,i%2?[352,160]:[224,224]);
   assert(best>740 && peak.every((v,k)=>Math.abs(v-want[k])<=1),state.label+' peak '+i);
   assert.equal(mask,0,'outline '+i);
   if(i<2||(state===circle&&i===3)||(state===both&&i===2))assert.equal(change,0,'other shape '+i);
  });
 }
 assert(circle.cells[2].change>1000&&both.cells[3].change>1000);
 assert.equal(reset.delta,0);
 assert(info.contexts.some(s=>s.startsWith(backend)));
 assert(log.some(s=>s.includes('backend: '+(backend==='webgpu'?'BrowserWebGpu':'Gl')+',')));
 if(backend==='webgpu')assert.equal(info.adapter.isFallbackAdapter,false);
 assert(!log.some(s=>/exception |%cERROR|shader.*failed|pipeline.*failed/i.test(s)));
 console.log(backend+' PASS');
 } catch(e){console.error(e);process.exitCode=1}
 finally{fs.writeFileSync(path.join(folder,'console.log'),log.join('\n'));if(browser)await browser.close();server.close()}
})
