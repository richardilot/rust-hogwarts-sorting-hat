import{open,save}from'./lib.mjs';import fs from'fs';
let[b,g]=await open('relief.html');console.log('seal',save('img/seal.webp',await g.evaluate(()=>seal())),'frame',save('img/frame.webp',await g.evaluate(()=>frame())));await b.close();
// Hat frames, in sheet order
const L=(a,b,t)=>a+(b-a)*t,F={};for(let i=0;i<10;i++)F['i'+i]={sway:L(-.06,.1,i/9),squash:1+.012*Math.sin(i/9*3.14),lookx:L(-.012,.012,i/9)};
F.b1={sway:.02,squash:1.012,lid:-.1};F.b2={sway:.02,squash:1.012,lid:-.65,browL:-.04,browR:.0};
[[.25,.04,.1,1],[.6,.09,.2,.985],[.9,.11,.26,.97],[1,.12,.22,.975],[.7,.09,.08,.99],[.35,.04,-.06,1.01],[.1,.01,-.03,1.005]].forEach(([k,br,tw,sq],i)=>F['c'+i]={sway:L(.02,-.12,k),twist:tw,browL:-.02+br,browR:.03+br,looky:.028*k,lookx:.02*k,lid:.3+.18*k,squash:sq});
[.22,.5,.8].forEach((j,i)=>F['t'+i]={sway:.02+.02*i,jaw:j,browR:.03+.03*i,squash:1+.012*i});
for(let i=0;i<8;i++){const k=L(-1,1,i/7);F['j'+i]={twist:.55*k,sway:-.08*k,browL:.03-.09*k,browR:.03+.09*k,lid:.05+.1*Math.abs(k),lookx:.03*k,jaw:[.1,.3,.12,.4,.15,.35,.1,.25][i],squash:1-.02*Math.abs(k)}}
Object.assign(F,{v0:{squash:.93,lid:-.4,browL:-.06,browR:-.05},v1:{squash:.87,lid:-.65,browL:-.08,browR:-.07},v2:{squash:1.06,lid:.6,jaw:.7,browL:.09,browR:.1},v3:{squash:1.12,lid:.8,jaw:1.05,browL:.13,browR:.14,sway:-.05},v4:{squash:1.08,lid:.75,jaw:.9,browL:.12,browR:.13,sway:.03},v5:{squash:1.03,lid:.5,jaw:.4,browL:.05,browR:.08}});
const names=Object.keys(F);console.log(names.length);[b,g]=await open('hat.html');const w=440,h=409,C=9,RW=4;
await g.evaluate((w,h,C,RW)=>{window.sheet=document.createElement('canvas');sheet.width=w*C;sheet.height=h*RW},w,h,C,RW);
for(let i=0;i<names.length;i++)await g.evaluate(async(o,w,h,i,C)=>{await shoot(o,w,h,.5);sheet.getContext('2d').drawImage(c,(i%C)*w,Math.floor(i/C)*h)},F[names[i]],w,h,i,C);
console.log('hat sheet',save('img/hat.webp',await g.evaluate(()=>sheet.toDataURL('image/webp',.5))));fs.writeFileSync('hatframes.json',JSON.stringify(names));await b.close();
