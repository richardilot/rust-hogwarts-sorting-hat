// House crests, sculpted as one casting: limbs melt into a single surface, then fur, feathers and folds are carved along it.
MATS[19]={a:[.016,.014,.016],me:0,g:.9};MATS[21]={a:[.034,.031,.034],me:0,g:1.5};MATS[22]={a:[.62,.59,.53],me:0,g:.45};
MATS[1]={a:[.74,.43,.11],me:1};MATS[2]={a:[.42,.45,.50],me:1};
let AN,seed=7;const rnd=()=>{seed=(seed*16807)%2147483647;return seed/2147483647},lerp=(a,b,t)=>a+(b-a)*t,sst=(a,b,x)=>{x=Math.max(0,Math.min(1,(x-a)/(b-a)));return x*x*(3-2*x)};
const px=(x,y)=>{const X=(x-X0)*S|0,Y=(y-Y0)*S|0;return X<0||Y<0||X>=W||Y>=H?-1:Y*W+X};
function spline(p,step=.35){const out=[];for(let i=0;i<p.length-1;i++){const g=j=>p[Math.max(0,Math.min(p.length-1,j))],[a,b,c,d]=[g(i-1),g(i),g(i+1),g(i+2)],n=Math.max(2,Math.ceil(Math.hypot(c[0]-b[0],c[1]-b[1])/step));
 for(let k=0;k<n+(i==p.length-2);k++){const t=k/n;out.push(b.map((_,q)=>.5*(2*b[q]+(c[q]-a[q])*t+(2*a[q]-5*b[q]+4*c[q]-d[q])*t*t+(3*b[q]-a[q]-3*c[q]+d[q])*t*t*t)))}}return out}
// fuse limbs [x,y,radius,(lift)] into one skin; DX,DY remember which way the limb runs, for the fur
let DX,DY;
function body(limbs,{z=1.5,m=1,k=16,c=.75,seam=1.6,animal=true}={}){const Q=new Float32Array(N).fill(-1e3),LZ=new Float32Array(N),VX=new Float32Array(N),VY=new Float32Array(N),q=new Float32Array(N),ix=new Int32Array(N);
 for(const L of limbs){const p=spline(L.map(v=>[v[0],v[1],v[2],v[3]||0]));let a0=W,a1=0,b0=H,b1=0;const used=[];
  p.forEach(([x,y,r],n)=>{r=Math.max(.12,r);const X=(x-X0)*S,Y=(y-Y0)*S,g=(r+Math.min(4,r+.8))*S,y0=Math.max(0,Y-g|0),y1=Math.min(H-1,Y+g|0),x0=Math.max(0,X-g|0),x1=Math.min(W-1,X+g|0);a0=Math.min(a0,x0);a1=Math.max(a1,x1);b0=Math.min(b0,y0);b1=Math.max(b1,y1);
   for(let yy=y0;yy<=y1;yy++)for(let xx=x0;xx<=x1;xx++){const j=yy*W+xx,v=r*r-((xx-X)**2+(yy-Y)**2)/S/S+1e3;if(v>q[j]){q[j]=v;ix[j]=n}}});
  for(let y=b0;y<=b1;y++)for(let x=a0;x<=a1;x++){const j=y*W+x;if(!q[j])continue;const v=q[j]-1e3;q[j]=0;const n=ix[j],A=p[Math.max(0,n-1)],B=p[Math.min(p.length-1,n+1)],l=Math.hypot(B[0]-A[0],B[1]-A[1])||1,tx=(B[0]-A[0])/l,ty=(B[1]-A[1])/l,K=Math.min(k,Math.max(1.2,p[n][2]**2*.9));
   if(Q[j]<-900){Q[j]=v;LZ[j]=p[n][3];VX[j]=tx;VY[j]=ty}else{const t=Math.max(0,Math.min(1,.5+.5*(v-Q[j])/K));Q[j]=lerp(Q[j],v,t)+K*t*(1-t);LZ[j]=lerp(LZ[j],p[n][3],t);VX[j]=lerp(VX[j],tx,t);VY[j]=lerp(VY[j],ty,t)}}}
 for(let j=0;j<N;j++)if(Q[j]>0){const h=z+LZ[j]+c*Math.sqrt(Q[j]);if(animal&&AN[j]){const t=Math.max(0,Math.min(1,.5+.5*(h-Z[j])/seam));Z[j]=lerp(Z[j],h,t)+seam*t*(1-t);if(t>.5){MT[j]=m;DX[j]=VX[j];DY[j]=VY[j]}}else if(h>Z[j]||animal){Z[j]=Math.max(h,Z[j]);MT[j]=m;DX[j]=VX[j];DY[j]=VY[j]}if(animal)AN[j]=1}}
// one lock of fur or one feather, raised out of the surface underneath (or lying on a plane)
function strand(x,y,a,len,w,{c=0,amp=1,base=null,z=0,tilt=0,groove=2,gd=.28,m=0,blunt=false,shaft=0,rise=1}={}){const r=len*(1+Math.abs(c))+w,tx=Math.cos(a),ty=Math.sin(a),o=px(x,y);if(o<0)return;const hr=base?base[o]:0;if(base&&!m)m=MT[o];const ph=rnd()*6;
 const y0=Math.max(0,(y-r-Y0)*S|0),y1=Math.min(H-1,(y+r-Y0)*S|0),x0=Math.max(0,(x-r-X0)*S|0),x1=Math.min(W-1,(x+r-X0)*S|0);
 for(let yy=y0;yy<=y1;yy++)for(let xx=x0;xx<=x1;xx++){const dx=xx/S+X0-x,dy=yy/S+Y0-y,u=(dx*tx+dy*ty)/len;if(u<0||u>1)continue;const hw=w*.5*(blunt?(u<.78?.62+.38*sst(0,.4,u):Math.sqrt(Math.max(0,1-((u-.78)/.22)**2))):(u<.35?.6+.4*sst(0,.35,u):Math.pow(1-((u-.35)/.65)**1.5,.85)));if(hw<.02)continue;const v=(-dx*ty+dy*tx-c*len*u*u)/hw;if(v<-1||v>1)continue;const j=yy*W+xx;let b;
  if(base)b=AN[j]?Math.max(base[j],hr*(1-u)*.5):Math.max(.6,hr*(1-u*.85)*.62);else b=z+tilt*v;
  const pr=base?(blunt?sst(0,.7,u):sst(0,.5,u)*(1-.6*sst(.6,1,u))):1,h=b+amp*pr*(base?Math.pow(1-v*v,1.25):1-Math.pow(Math.abs(v),2.4))-amp*gd*pr*(.5+.5*Math.cos(v*groove*3.14+ph*(blunt?0:.25)))+(shaft&&Math.abs(v)<.16?shaft*(1-Math.abs(v)/.16):0)-(shaft?.10*Math.max(0,Math.sin((u*len*2.1-Math.abs(v)*1.6)*3.14)):0);
  if(h>Z[j]){Z[j]=h;if(m)MT[j]=m;if(base)AN[j]=AN[j]||2}}}
// soft modelling tools: positive h raises, negative presses in
function press(pts,w,h,m=0,only=true){const p=spline(pts.length>1?pts:[pts[0],[pts[0][0]+.01,pts[0][1]]],.2),D=new Map;for(const q of p){const R=w*2.2,y0=Math.max(0,(q[1]-R-Y0)*S|0),y1=Math.min(H-1,(q[1]+R-Y0)*S|0),x0=Math.max(0,(q[0]-R-X0)*S|0),x1=Math.min(W-1,(q[0]+R-X0)*S|0),f=q[2]===undefined?1:q[2];for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++){const j=y*W+x,d=((x/S+X0-q[0])**2+(y/S+Y0-q[1])**2)/w/w,v=f*Math.exp(-d*1.6);if(v>(D.get(j)||0))D.set(j,v)}}for(const[j,v]of D)if(!only||AN[j]){Z[j]+=h*v;if(m&&v>.45)MT[j]=m}}
// ---------- the shield: rim, scrolls and acanthus cast together ----------
const OUT='M50 -1C58 7 69 9 80 5L91 9C92 15 95 19 99 22 93 31 93 42 96 54 98 80 79 104 50 121 21 104 2 80 4 54 7 42 7 31 1 22 5 19 8 15 9 9L20 5C31 9 42 7 50 -1Z';
const INN='M50 13C58 18.500 69 20 79 17 80.500 24 83 27.500 86.500 30 83.500 39 84 48 85 57 85.500 77 71 95 50 108 29 95 14.500 77 15 57 16 48 16.500 39 13.500 30 17 27.500 19.500 24 21 17 31 20 42 18.500 50 13Z';
const trace=(d,n=260)=>{const e=document.createElementNS('http://www.w3.org/2000/svg','path');e.setAttribute('d',d);const L=e.getTotalLength();return Array.from({length:n+1},(_,i)=>{const p=e.getPointAtLength(L*i/n);return[p.x,p.y]})};
function shieldBase(m,bars){AN=new Uint8Array(N);DX=new Float32Array(N);DY=new Float32Array(N);const limbs=[],veins=[];
 // S- and C-scrolls: swelling in the middle, rolled up tightly at the ends
 const roll=(cx,cy,r,a,turn,dir,n=16)=>Array.from({length:n+1},(_,i)=>{const t=i/n,q=r*(1-.82*t),b=a+dir*turn*6.283*t;return[cx+Math.cos(b)*q,cy+Math.sin(b)*q,lerp(1.75,.85,t)]});
 const half=[];const S2=(...x)=>half.push(x);
 const vol=(A,mid,B)=>{const a=roll(...A).reverse(),b=roll(...B);return[...a,...mid,...b]};
 half.push(vol([1.500,28,4.2,1.2,1.15,1],[[3.500,36,2.7],[4.500,42,2.6]],[-1,47.500,4,-.4,1.2,1]));
 half.push(vol([-1.500,59,4.4,.6,1.15,-1],[[3.500,66,2.9],[5,73,2.8]],[2.500,80,4.4,-.5,1.2,1]));
 half.push(vol([9.500,90,4.2,.1,1.15,-1],[[17,96,2.8],[21,101,2.6]],[21.500,107,3.900,-.7,1.2,1]));
 half.push(vol([33,111,3.2,-.1,1.1,-1],[[40,114.500,2.300]],[44,121,2.600,-1,1,1]));
 half.push(vol([1.500,11.500,4,1.0,1.15,1],[[8.500,9.500,2.500],[12,5.500,2.500]],[14.500,-1,4,1.6,1.15,-1]));
 half.push(vol([27.500,-1,4,1.6,1.15,1],[[35,4,2.600],[41,2.500,2.500]],[42.500,-5,3.400,1.2,1.1,-1]));
 const mirror=p=>p.map(q=>[100-q[0],...q.slice(1)]);for(const p of half){limbs.push(p,mirror(p));veins.push(p,mirror(p))}
 limbs.push(trace(OUT).map(p=>[...p,1.500,.8]));body(limbs,{z:-1,m,k:5,c:.95,animal:false});AN.fill(1);for(const v of veins)press(v.map(p=>[p[0],p[1],Math.min(1,p[2]/2)]),.42,-.75);
 // acanthus leaves curling out of the joints
 const leaf=(x,y,a,l,w,c=0,q=0)=>{for(const s of[-1,1])for(const[u,d,e]of[[.12,.85,.5],[.32,.62,.52],[.52,.42,.42]])strand(x+Math.cos(a)*l*u,y+Math.sin(a)*l*u,a+s*d,l*e,w*.62,{z:q-.1,c:-s*.18+c,amp:1.1,tilt:-.25*s,groove:1.500,gd:.3,m});strand(x,y,a,l,w*.72,{z:q+.35,c,amp:1.3,groove:2,gd:.35,m})};
 mir(s=>{const L=(x,y,a,l,w,c=0,q=.2)=>leaf(mx(s,50-x),y,s<0?a:Math.PI-a,l,w,s<0?c:-c,q);L(3,53,2.95,10,7,.15);L(5,85,2.5,10,7,.2);L(24,108,2.2,9,6.500,.2);L(22,2,-1.7,8,6,0)});
 leaf(50,3,-1.571,18,12,0,1);leaf(50,117,1.571,13,9,0,1);
 add(P(OUT),{z:.2,r:2.2,d:2.4,m});const k=(f,q)=>{const p=new Path2D();p.addPath(P(f),new DOMMatrix([q,0,0,q,50*(1-q),59*(1-q)]));return p};
 add(k(OUT,.945),{z:.3,r:1.6,d:.35,m:bars?19:9});
 // a running vine chased into the border
 mir(s=>{const X=x=>mx(s,50-x);for(const[pts,n]of[[[[44,11.500],[36,15],[28,15.500],[21,12.500]],5],[[[32,100],[22,90],[14.500,78],[10.500,64],[9.500,50],[11.500,37],[12.500,27],[13.500,19]],13]]){const p=spline(pts,.5),v=p.map((q,i)=>[X(q[0]+Math.sin(i*.42)*.55),q[1]+Math.cos(i*.42)*.2]);body([v.map(q=>[...q,.55])],{z:.35,m,k:1,animal:false,c:1});
  for(let i=0;i<n;i++){const g=Math.floor((i+.3)/n*(v.length-3)),[x,y]=v[g],[x2,y2]=v[g+2],a=Math.atan2(y2-y,x2-x),o=i%2?1:-1;for(const d of[.15,.75,1.3])strand(x,y,a+o*d,4.300-Math.abs(d-.75)*1.4,2.100,{z:.5,amp:.85,c:-o*.12,groove:1,gd:.25,m})}}});
 leaf(50,16.500,-1.571,8.500,6,0,.6);
 add(P(INN),{z:.9,r:1.8,d:2.5,m});add(k(INN,.935),{z:-1.4,r:2.5,d:.5,m:9});
 if(bars){const b=new Path2D();for(const[x,w]of[[22,10],[44,12],[68,10]])b.rect(x,8,w,51);for(const[x,w]of[[12,10],[32,12],[56,12],[78,10]])b.rect(x,59,w,56);add(b,{z:-1.1,r:.8,d:.3,m:19,clip:k(INN,.925)})}
 leaf(50,107,-1.571,9.500,8,0,-.6);AN.fill(0)}
const eye=(x,y,r,m=1,a=0)=>{press([[x,y]],r*1.9,-.8);press([[x,y]],r,1.0,m);press([[x-.15*r,y]],r*.36,-.7,6)};
const near=(x,y,a,b,r)=>Math.max(0,1-Math.hypot(x-a,y-b)/r);
// polish: rounds off tool marks but keeps real edges (an edge-preserving blur of the height)
function polish(times=2,r=5,range=.9){for(let n=0;n<times;n++){const o=Z.slice();for(let y=r;y<H-r;y++)for(let x=r;x<W-r;x++){const j=y*W+x,z=o[j];if(z<-50)continue;let s=0,w=0;for(let b=-r;b<=r;b++)for(let a=-r;a<=r;a++){const d=a*a+b*b;if(d>r*r)continue;const v=o[j+b*W+a],q=(v-z)/range;if(q*q>6)continue;const g=Math.exp(-d/(r*r*.45)-q*q);s+=v*g;w+=g}Z[j]=s/w}}}
FIELD.gryffindor=[[.17,.006,.010]];FIELD.hufflepuff=[[.62,.33,.03]];FIELD.ravenclaw=[[.010,.040,.17]];FIELD.slytherin=[[.006,.070,.034]];

// ---------- the four animals: cut out of the owner's reference picture (crest-reference.png) ----------
// view: crop origin, screen-to-picture scale and origin of the traced outline; place: units per picture pixel and centre
// one metal per animal: brightness comes from the picture, colour from this ramp, so enlarged colour speckle disappears
const GOLD=[[0,20,9,3],[.22,84,46,12],[.45,158,104,32],[.68,216,164,66],[.86,247,214,128],[1,255,244,200]],STEEL=[[0,10,12,15],[.3,70,75,84],[.6,158,164,174],[.85,222,226,233],[1,250,251,255]],COAT=[[0,6,6,8],[.3,58,57,62],[.6,150,147,146],[.85,226,221,212],[1,250,247,240]];
const ramp=(R,t)=>{t=Math.max(0,Math.min(1,t));let i=1;while(i<R.length-1&&R[i][0]<t)i++;const a=R[i-1],b=R[i],f=(t-a[0])/(b[0]-a[0]);return[1,2,3].map(q=>lerp(a[q],b[q],f))};
const CUT={
gryffindor:{o:[176,68],g:[0,0,7.1],c:[240,133],k:.97,at:[51.5,59],tone:GOLD,lv:[.06,.86],fine:.75,lit:.17,solid:[440,532,500,528,525,545,525,600,490,598,455,575],matte:(r,g,b)=>sst(38,92,g),
 p:[360,250,370,160,500,160,580,230,590,300,640,288,672,303,684,345,690,420,682,480,684,570,640,590,635,640,620,700,600,745,560,757,505,757,480,650,300,690,275,640,340,600,350,530,230,508,225,418,340,405,230,290,235,232,320,235]},
slytherin:{o:[520,68],g:[966,0,8.625],c:[569,136],k:1.0,at:[50.500,58],tone:STEEL,lv:[.10,.88],fine:.35,hair:7,lit:.26,path:[[1352,322,30],[1395,297,36],[1450,287,40],[1510,312,44],[1546,372,46],[1536,450,46],[1482,520,46],[1400,565,46],[1310,602,49],[1238,655,51],[1212,735,52],[1242,815,51],[1312,864,49],[1390,870,46],[1468,850,44],[1540,825,42],[1598,770,42],[1612,700,42],[1560,645,42],[1485,637,41],[1420,672,39],[1405,722,36],[1445,755,33],[1505,780,30],[1548,820,27],[1550,865,22],[1515,900,16],[1476,926,8]],matte:(r,g,b)=>1-sst(13,27,g-r),
 p:[1180,395,1230,330,1300,265,1440,245,1560,290,1600,400,1570,520,1480,600,1550,600,1650,660,1665,760,1620,870,1560,925,1470,932,1350,925,1220,870,1155,770,1155,660,1230,570,1370,520,1440,470,1290,440,1240,500,1190,470]},
hufflepuff:{o:[176,262],g:[0,966,7.918],c:[242,330],k:.93,at:[50,58.500],blue:1,flow:(x,y)=>y<311+Math.max(0,x-236)*-.35?null:x>263&&y>349?.25:x<229&&y>318&&y<337?2.85:x<240&&y>352?2.7:1.6-(x-240)*.013+.10*Math.sin(y*.35+x*.2),tone:COAT,lv:[.03,.92],fine:1.35,lit:.10,matte:(r,g,b)=>1-sst(62,112,r-b),
 p:[320,1255,400,1175,540,1170,595,1210,612,1310,662,1420,712,1500,727,1680,790,1685,795,1725,720,1762,610,1770,590,1815,490,1815,485,1762,300,1775,290,1735,340,1700,345,1600,385,1545,235,1545,230,1480,370,1440,400,1330,325,1300]},
ravenclaw:{o:[505,262],g:[966,966,7.918],c:[566,320],k:.93,at:[50,57],tone:GOLD,lv:[.05,.80],fine:.7,lit:.17,matte:(r,g,b,x,y)=>Math.hypot(x-566,y-327)<56?sst(-10,20,r-b)*sst(26,58,r):sst(.16,.36,(r-b)/(r+1))*sst(28,60,r),
 p:[1043,1082,1110,1148,1200,1206,1330,1262,1394,1318,1424,1424,1488,1420,1506,1295,1650,1206,1715,1166,1780,1116,1845,1035,1862,1090,1900,1075,1892,1145,1905,1150,1890,1240,1872,1270,1835,1330,1770,1400,1700,1530,1600,1605,1740,1630,1752,1690,1712,1735,1690,1775,1600,1798,1500,1790,1492,1830,1380,1825,1370,1758,1270,1735,1255,1680,1340,1665,1358,1620,1330,1590,1265,1602,1262,1550,1290,1510,1230,1480,1130,1370,1060,1290,1030,1210,1040,1180,1028,1130]}};
const pic=u=>new Promise((y,n)=>{const i=new Image;i.onload=()=>y(i);i.onerror=n;i.src=u});
const sheet=(w,h)=>{const c=document.createElement('canvas');c.width=w;c.height=h;const k=c.getContext('2d',{willReadFrequently:true});k.imageSmoothingQuality='high';return[c,k]};
// ---- redraw: rebuild the enlarged picture as crisp strokes, following its own contours ----
function soft(a,w,h,r){for(let n=0;n<2;n++){const b=new Float32Array(w*h),c=new Float32Array(w*h),k=1/(2*r+1);for(let y=0;y<h;y++){let s=0;for(let x=-r;x<=r;x++)s+=a[y*w+Math.max(0,x)];for(let x=0;x<w;x++){b[y*w+x]=s*k;s+=a[y*w+Math.min(w-1,x+r+1)]-a[y*w+Math.max(0,x-r)]}}for(let x=0;x<w;x++){let s=0;for(let y=-r;y<=r;y++)s+=b[Math.max(0,y)*w+x];for(let y=0;y<h;y++){c[y*w+x]=s*k;s+=b[Math.min(h-1,y+r+1)*w+x]-b[Math.max(0,y-r)*w+x]}}a=c}return a}
function grain(L,w,h,rho){const g=soft(L,w,h,2),E=new Float32Array(w*h),F=new Float32Array(w*h),G=new Float32Array(w*h);for(let y=1;y<h-1;y++)for(let x=1;x<w-1;x++){const i=y*w+x,a=g[i+1]-g[i-1],b=g[i+w]-g[i-w];E[i]=a*a;F[i]=a*b;G[i]=b*b}const e=soft(E,w,h,rho),f=soft(F,w,h,rho),k=soft(G,w,h,rho),T=new Float32Array(w*h);for(let i=0;i<w*h;i++)T[i]=.5*Math.atan2(2*f[i],e[i]-k[i])+Math.PI/2;return T}
const tap=(a,w,h,x,y)=>{x=Math.max(0,Math.min(w-1.01,x));y=Math.max(0,Math.min(h-1.01,y));const i=x|0,j=y|0,f=x-i,g=y-j,q=j*w+i;return(a[q]*(1-f)+a[q+1]*f)*(1-g)+(a[q+w]*(1-f)+a[q+w+1]*f)*g};
function along(a,T,w,h,len,on){const o=new Float32Array(w*h),S=1.5,n=Math.ceil(len*2/S);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const i=y*w+x;if(!on[i]){o[i]=a[i];continue}let s=a[i],k=1;for(const d of[1,-1]){let X=x,Y=y,cx=Math.cos(T[i])*d,cy=Math.sin(T[i])*d;for(let m=1;m<=n;m++){X+=cx*S;Y+=cy*S;if(X<0||Y<0||X>=w-1||Y>=h-1)break;const t=T[(Y|0)*w+(X|0)];let p=Math.cos(t),q=Math.sin(t);if(p*cx+q*cy<0){p=-p;q=-q}cx=p;cy=q;const g=Math.exp(-((m*S/len)**2)*1.5);s+=g*tap(a,w,h,X,Y);k+=g}}o[i]=s/k}return o}
function shock(L,T,w,h,r,on){const g=soft(L,w,h,3),o=L.slice();for(let y=4;y<h-4;y++)for(let x=4;x<w-4;x++){const i=y*w+x;if(!on[i])continue;const nx=-Math.sin(T[i]),ny=Math.cos(T[i]),v=tap(g,w,h,x+nx*4,y+ny*4)+tap(g,w,h,x-nx*4,y-ny*4)-2*g[i];if(Math.abs(v)<.0015)continue;let m=L[i];for(let d=-r;d<=r;d++){const q=tap(L,w,h,x+nx*d,y+ny*d);m=v>0?Math.min(m,q):Math.max(m,q)}o[i]=lerp(L[i],m,Math.min(1,Math.abs(v)*60))}return o}
// scales laid along the serpent's own path: s runs down the body, v across it
function scales(d,w,h,U){const p=spline(d.path.map(([x,y,r])=>[(x-d.g[0])/d.g[2]*U,(y-d.g[1])/d.g[2]*U,r/d.g[2]*U]),1.5),k=new Float32Array(w*h),q=new Float32Array(w*h).fill(-9),H=new Float32Array(w*h);let S=0;p.forEach(([x,y,r],n)=>{const a=p[Math.max(0,n-2)],b=p[Math.min(p.length-1,n+2)],l=Math.hypot(b[0]-a[0],b[1]-a[1])||1,tx=(b[0]-a[0])/l,ty=(b[1]-a[1])/l;if(n)S+=Math.hypot(x-p[n-1][0],y-p[n-1][1])/Math.max(14,r);const top=n/p.length>.80?.5:0,R=r*1.15;
  for(let Y=Math.max(0,y-R|0);Y<=Math.min(h-1,y+R);Y++)for(let X=Math.max(0,x-R|0);X<=Math.min(w-1,x+R);X++){const dx=X-x,dy=Y-y,D=(dx*dx+dy*dy)/r/r;if(D>1.32)continue;const i=Y*w+X,z=1-D+(D<1?top:0);if(z<=q[i])continue;q[i]=z;const v=Math.max(-1,Math.min(1,(-dx*ty+dy*tx)/r)),s=S+(dx*tx+dy*ty)/Math.max(14,r),as=Math.asin(v)/1.5708;
   // overlapping rounded scales in staggered rows
   const row=s/.30,P=4.200;let best=0;for(let m=-1;m<=1;m++){const g=Math.floor(row)+m,off=(g&1)*.5,c=Math.round(as*P-off)+off,f=row-g,uu=(as*P-c)/.56,ww=(f-.15)/1.150;const e2=uu*uu+Math.max(0,ww)**2+(ww<0?ww*ww*12:0);if(e2<1)best=Math.max(best,(1-e2)**.5*(.55+.45*Math.min(1,f+.35)))}
   H[i]=best;k[i]=sst(0,26,n)*(1-sst(.97,1.1,Math.sqrt(D)))}});return{k,h:H}}
async function animal(name,U=10){const d=CUT[name],im=await pic('crest-reference.png'),[ox,oy]=d.o,w=126,h=126,w2=w*U,h2=h*U,n2=w2*h2,[c,k]=sheet(w2,h2);k.drawImage(im,ox,oy,w,h,0,0,w2,h2);
 const[c1,k1]=sheet(w2,h2);k1.filter='blur(4px)';k1.drawImage(c,0,0);const A=k1.getImageData(0,0,w2,h2),o=A.data;
 for(let i=0;i<n2;i++){o[i*4+3]=0}const area=(p,b)=>{const[,q]=sheet(w2,h2);q.filter='blur('+b+'px)';q.beginPath();for(let i=0;i<p.length;i+=2)q.lineTo((p[i]-d.g[0])/d.g[2]*U,(p[i+1]-d.g[1])/d.g[2]*U);q.fill();return q.getImageData(0,0,w2,h2).data},M=area(d.p,4),F=d.solid?area(d.solid,5):null;
 let mt=new Float32Array(n2),L=new Float32Array(n2);for(let i=0;i<n2;i++){const r=o[i*4],g=o[i*4+1],b=o[i*4+2];L[i]=(d.blue?b:.3*r+.55*g+.15*b)/255;mt[i]=Math.max(d.matte(r,g,b,ox+i%w2/U,oy+(i/w2|0)/U)*M[i*4+3]/255,F?F[i*4+3]/255:0)}
 const wide=soft(mt,w2,h2,8),on=new Uint8Array(n2);for(let i=0;i<n2;i++)on[i]=wide[i]>.01?1:0;
 // local contrast first, then alternate "smooth along the stroke" and "sharpen across it"
 const lo=soft(L,w2,h2,14);for(let i=0;i<n2;i++)L[i]=(L[i]+(L[i]-lo[i])*.7-d.lv[0])/(d.lv[1]-d.lv[0]);
 const L0=L.slice(),lie=t=>{if(d.flow)for(let i=0;i<n2;i++){const a=d.flow(ox+i%w2/U,oy+(i/w2|0)/U);if(a!==null)t[i]=a}return t};let T;for(let n=0;n<3;n++){T=lie(grain(L,w2,h2,6));L=along(L,T,w2,h2,4.500,on);L=shock(L,T,w2,h2,2,on)}
 L=along(L,lie(grain(L,w2,h2,5)),w2,h2,2.500,on);for(let i=0;i<n2;i++)L[i]=L[i]*.72+L0[i]*.28;
 T=lie(grain(L0,w2,h2,16));const Sc=d.path?scales(d,w2,h2,U):null;if(Sc){const sm=soft(L0,w2,h2,6);for(let i=0;i<n2;i++)if(Sc.k[i])L[i]=lerp(L[i],sm[i]*.92+.02,Sc.k[i])}
 // the outline gets the same treatment, so it comes out as one clean line
 mt=soft(mt,w2,h2,4);
 // new fine engraving that runs with the fur and feathers
 let e=new Float32Array(n2);seed=17;for(let i=0;i<n2;i++)e[i]=rnd();e=soft(e,w2,h2,1);const E=along(e,T,w2,h2,d.hair||22,on),Es=soft(E,w2,h2,6);
 // relight: brightness doubles as height, giving bevelled strokes and a rounded rim
 const Hh=new Float32Array(n2),round=soft(mt,w2,h2,9);for(let i=0;i<n2;i++)Hh[i]=L[i]*5+(E[i]-Es[i])*d.fine*40*(Sc?1-Sc.k[i]:1)+round[i]*9+(Sc?Sc.h[i]*Sc.k[i]*5:0);const hs=soft(Hh,w2,h2,1);
 for(let y=1;y<h2-1;y++)for(let x=1;x<w2-1;x++){const i=y*w2+x,a=sst(.44,.56,mt[i]);if(!on[i]){o[i*4+3]=0;continue}const gx=hs[i+1]-hs[i-1],gy=hs[i+w2]-hs[i-w2],l=(gx*.62+gy*.78),v=ramp(d.tone,sst(-.04,1.06,L[i])*.45+L[i]*.55+Math.max(-.2,Math.min(.22,l*d.lit))+(E[i]-Es[i])*d.fine*(Sc?1-Sc.k[i]:1)+(Sc?(Sc.h[i]-.62)*.42*Sc.k[i]:0));for(let q=0;q<3;q++)o[i*4+q]=v[q];o[i*4+3]=255*a}
 k.clearRect(0,0,w2,h2);k.putImageData(A,0,0);return[c,d,w,h]}
window.crest=async(k,q)=>{reset();shieldBase({gryffindor:1,hufflepuff:1}[k]||2,k=='hufflepuff');polish(1,3,.7);const base=await pic(render(FIELD[k][0],FIELD[k][0],1)),[c,x]=sheet(base.width,base.height),f=base.width/WU,[a,d,w,h]=await animal(k);x.drawImage(base,0,0);
 x.shadowColor='#000c';x.shadowBlur=2.2*f;x.shadowOffsetX=.9*f;x.shadowOffsetY=1.500*f;x.drawImage(a,(d.at[0]-(d.c[0]-d.o[0])*d.k-X0)*f,(d.at[1]-(d.c[1]-d.o[1])*d.k-Y0)*f,w*d.k*f,h*d.k*f);return c.toDataURL('image/webp',q)};
