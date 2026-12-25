// Places the pre-rendered sprites with the same camera the 3D hall was rendered with, in five depth layers.
// The mock-up turns each layer into one <svg>; the app (export.mjs) puts the hall pictures in CSS instead, so that a
// phone never downloads the wide hall.
import{WIDE,TALL}from'./cams.mjs';
let seed=7;const rnd=()=>{seed=(seed*16807)%2147483647;return seed/2147483647},r=n=>Math.round(n*10)/10;
const PO=[1,2,3,2,1,3];
const flame=(x,y,k,i)=>`<g transform="translate(${r(x)} ${r(y)}) scale(${k.toFixed(3)})"><use href="#fire" class="fl f${i%4}"/></g>`;
// The two crowd frames of student v; in the mock-up all four scarves are present and CSS picks one.
const mockCheer=v=>[0,1].map(k=>`<g class="ch ch${k}"><use href="#c${v}${k}"/>${PO[v]==3?[0,1,2,3].map(h=>`<use href="#k${h}${k}" class="sc sc${h}"/>`).join(''):''}</g>`).join('');
export const holdsScarf=v=>PO[v]==3;
// Returns [[layer, [part, ...]], ...]: a number is hall picture n, a string is SVG markup.
export function build(id,c,w,h,o,cheer=mockCheer){const P=(X,Y,Z)=>[r(c.cx+X*c.f/Z),r(c.hy-(Y-c.cam)*c.f/Z)];let n=0;
 const stu=(X,Z,near)=>{const[x,y]=P(X,near?-.55:0,Z),s=c.f/Z/100*(near?1.12:1.02),i=n++,v=(i*5+Math.floor(rnd()*2)*3)%6,m=rnd(),cl=m<.2?` lean l${i%4}`:m>.8?` look l${i%4}`:'';
  return`<g transform="translate(${x} ${y}) scale(${rnd()<.5&&PO[v]!=3?'-':''}${s.toFixed(3)} ${s.toFixed(3)})"><g class="rise d${i%5}"><g class="who${cl}"><g class="rest"><use href="#s${v}"/></g>${cheer(v)}</g></g></g>`};
 let bowls='',f=0;for(let k=Math.floor((c.z1-.6-c.z0)/c.bay);k>=1;k--){const Z=c.z0+k*c.bay;if(Z>=c.z1-.5)continue;for(const s of[-1,1]){const[x,y]=P(s*(c.hw-1.35),3.62,Z);bowls+=flame(x,y,c.f/Z/62,f++)}}
 let out='',inn='',cand='';const zn=c.tz-1.2,zf=c.z1-3,zs=[];for(let Z=zf;Z>=c.tz;Z-=o.ts)zs.push(Z+rnd()*.25);
 for(const s of c.sides>1?[-1,1]:[1]){zs.forEach(Z=>{out+=stu(s*(c.tcx+c.tw/2+.55),Z)});zs.forEach(Z=>{inn+=stu(s*(c.tcx-c.tw/2-.55),Z+.1)});for(let i=Math.floor((zf-zn)/1.7)-1;i>=0;i--){const Z=zn+1.7*(i+.5),[x,y]=P(s*c.tcx,1.7,Z);cand+=flame(x,y,c.f/Z/330,i)}}
 let fg='';for(let X=-Math.ceil(c.cx/c.f*o.fgZ/o.fs)*o.fs;X<=c.cx/c.f*o.fgZ+o.fs;X+=o.fs)if(Math.abs(X)>o.gap)fg+=stu(X+rnd()*.16-.08,o.fgZ,true);
 const fc=o.candles.map(([x,y,z],i)=>`<g class="bob b${i%4}"><g transform="translate(${x} ${y}) scale(${z})"><use href="#cndl"/><g transform="translate(0 -4) scale(.55)"><use href="#fire" class="fl f${(i+1)%4}"/></g></g></g>`).join('');
 return[['back',[0,bowls]],['flags',[2]],['mid',[out,1,cand+inn]],['front',[fg]],['air',[fc]]]}
export const SCENES=[['w',WIDE,1440,900,{ts:1.75,fgZ:5,gap:1.5,fs:1.12,candles:[[64,236,1.1],[158,420,.8],[322,440,.6],[470,372,.6],[536,420,.42],[590,346,.36],[850,340,.36],[908,426,.42],[974,366,.6],[1122,446,.6],[1284,410,.8],[1384,250,1.1]]}],
['t',TALL,390,844,{ts:1.65,fgZ:4,gap:.75,fs:1.1,candles:[[30,384,.6],[106,330,.36],[164,262,.28],[290,334,.38],[356,396,.6]]}]];
export const mockLayers=()=>SCENES.map(([id,c,w,h,o])=>build(id,c,w,h,o).map(([cls,parts])=>`<svg class="lay ${cls} ${id}" viewBox="0 0 ${w} ${h}" preserveAspectRatio="xMidYMid slice">${parts.map(k=>typeof k=='string'?k:`<image href="@${id}${k}@" x="${c.vb0[0]}" y="${c.vb0[1]}" width="${c.vb1[0]-c.vb0[0]}" height="${c.vb1[1]-c.vb0[1]}"/>`).join('')}</svg>`).join('\n')).join('\n');
const im=(id,f)=>`<image id="${id}" href="@${f}@" x="-100" y="-225" width="200" height="240"/>`;
export const fire=`<radialGradient id="glow"><stop stop-color="#ffc46a" stop-opacity=".75"/><stop offset=".22" stop-color="#ff9d3a" stop-opacity=".28"/><stop offset=".55" stop-color="#ff7a1e" stop-opacity=".08"/><stop offset="1" stop-color="#ff7a1e" stop-opacity="0"/></radialGradient>
<radialGradient id="fA" cx=".5" cy=".82" r=".8"><stop stop-color="#fff6c8"/><stop offset=".28" stop-color="#ffd257"/><stop offset=".6" stop-color="#ff8a1c"/><stop offset="1" stop-color="#d93a06" stop-opacity=".15"/></radialGradient><radialGradient id="fB" cx=".5" cy=".8" r=".7"><stop stop-color="#fff"/><stop offset=".6" stop-color="#ffe88a"/><stop offset="1" stop-color="#ffc23a" stop-opacity=".2"/></radialGradient>
<g id="fire"><circle r="105" cy="-12" fill="url(#glow)"/><path d="M2-44C4-34 15-26 14-12 13 0 6 5 0 5-7 5-14 0-14-11-14-20-9-23-8-31-5-27-4-25-3-22 1-28 3-35 2-44Z" fill="url(#fA)"/><path d="M1-24C3-18 8-14 7-7 6 1 3 3 0 3-4 3-7 0-7-6-7-12-2-16 1-24Z" fill="url(#fB)"/></g>`;
export const defs=[0,1,2,3,4,5].map(i=>im('s'+i,'s'+i)+im(`c${i}0`,`c${i}0`)+im(`c${i}1`,`c${i}1`)).join('')+[0,1,2,3].map(h=>im(`k${h}0`,`k${h}0`)+im(`k${h}1`,`k${h}1`)).join('')+`<image id="cndl" href="@candle@" x="-14" y="-6" width="28" height="87"/>
${fire}`;
