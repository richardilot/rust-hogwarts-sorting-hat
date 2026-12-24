// Height-field "carving": every shape is inflated from its outline, stacked, then lit like metal or enamel.
const CR=location.hash==='#crests',S=8,X0=-14,Y0=CR?-16:-8,WU=128,HU=CR?146:134,W=WU*S,H=HU*S,N=W*H;
let Z,MT,PH;const cv=new OffscreenCanvas(W,H),cx=cv.getContext('2d',{willReadFrequently:true});
let PL=null,CK=1,TK=1,TX=0,TY=0;const reset=()=>{Z=new Float32Array(N).fill(-99);MT=new Uint8Array(N);PH=new Float32Array(N)};
function edt(a,w,h){const INF=1e9,f=new Float64Array(Math.max(w,h)),d=new Float64Array(Math.max(w,h)),v=new Int32Array(Math.max(w,h)),z=new Float64Array(Math.max(w,h)+1);
 const one=n=>{let k=0;v[0]=0;z[0]=-INF;z[1]=INF;for(let q=1;q<n;q++){let s;do{const r=v[k];s=(f[q]+q*q-f[r]-r*r)/(2*q-2*r)}while(s<=z[k]&&--k>-1);k++;v[k]=q;z[k]=s;z[k+1]=INF}k=0;for(let q=0;q<n;q++){while(z[k+1]<q)k++;d[q]=(q-v[k])**2+f[v[k]]}};
 for(let x=0;x<w;x++){for(let y=0;y<h;y++)f[y]=a[y*w+x];one(h);for(let y=0;y<h;y++)a[y*w+x]=d[y]}for(let y=0;y<h;y++){for(let x=0;x<w;x++)f[x]=a[y*w+x];one(w);for(let x=0;x<w;x++)a[y*w+x]=d[x]}}
function bbox(draw){cx.setTransform(1,0,0,1,0,0);cx.clearRect(0,0,W,H);cx.setTransform(S,0,0,S,-X0*S,-Y0*S);cx.save();cx.transform(TK,0,0,TK,TX,TY);cx.fillStyle=cx.strokeStyle='#000';cx.lineCap=cx.lineJoin='round';draw(cx);cx.restore();return cx.getImageData(0,0,W,H).data}
function add(p,{z=0,r=3,d=2,m=1,sw=0,clip=null}={}){const D=bbox(c=>{if(clip){c.save();c.clip(clip)}sw?(c.lineWidth=sw,c.stroke(p)):c.fill(p);if(clip)c.restore()});let x0=W,x1=0,y0=H,y1=0;
 for(let i=0;i<N;i++)if(D[i*4+3]>127){const x=i%W,y=i/W|0;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}if(x1<x0)return;x0=Math.max(0,x0-1);y0=Math.max(0,y0-1);x1=Math.min(W-1,x1+1);y1=Math.min(H-1,y1+1);
 const w=x1-x0+1,h=y1-y0+1,a=new Float64Array(w*h);for(let y=0;y<h;y++)for(let x=0;x<w;x++)a[y*w+x]=D[((y+y0)*W+x+x0)*4+3]>127?1e9:0;edt(a,w,h);
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){const q=a[y*w+x];if(q>0){const t=Math.min(1,Math.sqrt(q)/S/r/TK),i=(y+y0)*W+x+x0;Z[i]=z+d*Math.sqrt(1-(1-t)*(1-t));MT[i]=m;PH[i]=0}}}
function cut(p,sw,dep,m=0){const D=bbox(c=>{c.lineWidth=sw;c.stroke(p)});for(let i=0;i<N;i++){const a=D[i*4+3];if(a){Z[i]-=dep*a/255;if(m&&a>127)MT[i]=m}}}
const P=s=>new Path2D(s);
// a curved tuft / feather / flame
function tuft(x,y,len,w,a,c=0,blunt=.0){const p=new Path2D(),dx=Math.cos(a),dy=Math.sin(a),nx=-dy,ny=dx,q=(t,s)=>[x+dx*len*t+nx*(s*w+c*len*t*t),y+dy*len*t+ny*(s*w+c*len*t*t)];p.moveTo(...q(0,-.32));p.bezierCurveTo(...q(.3,-.62),...q(.75,-.5-blunt*.3),...q(1,-blunt*.2));p.bezierCurveTo(...q(1.02+blunt*.05,blunt*.1),...q(1.0,blunt*.2),...q(.97,blunt*.3));p.bezierCurveTo(...q(.75,.42+blunt*.3),...q(.3,.62),...q(0,.32));p.closePath();const l=new Path2D();l.moveTo(...q(.05,0));l.quadraticCurveTo(...q(.5,0),...q(.88,0));return[p,l]}
function feather(x,y,len,w,a,c,z,m,blunt=1){const[p,l]=tuft(x,y,len,w,a,c,blunt);add(p,{z,r:w*.42,d:1.5,m});const b=new Path2D(),dx=Math.cos(a),dy=Math.sin(a),nx=-dy,ny=dx,q=(t,s)=>[x+dx*len*t+nx*(s*w+c*len*t*t),y+dy*len*t+ny*(s*w+c*len*t*t)];for(let t=.15;t<.95;t+=1.5/len)for(const s of[-1,1]){b.moveTo(...q(t,0));b.lineTo(...q(t+.12,s*.42))}cut(b,.28,.22);cut(l,.55,-.45)}
function lock(x,y,len,w,a,c,z,m,d=2.6){const[p,l]=tuft(x,y,len,w,a,c);add(p,{z,r:w*.5,d,m});cut(l,.4,.5);const q=(s)=>{const[,k]=tuft(x-Math.sin(a)*w*s,y+Math.cos(a)*w*s,len*.8,w,a,c);return k};cut(q(.2),.28,.32);cut(q(-.2),.28,.32)}
function tube(pts,rad,z,m){pts=pts.map(p=>[p[0]*TK+TX,p[1]*TK+TY]);const r0=rad;rad=t=>r0(t)*TK;const n=700,at=t=>{const u=t*(pts.length-1),i=Math.min(pts.length-2,u|0),f=u-i,g=k=>pts[Math.max(0,Math.min(pts.length-1,k))],[a,b,c,d]=[g(i-1),g(i),g(i+1),g(i+2)];return[0,1].map(k=>.5*(2*b[k]+(c[k]-a[k])*f+(2*a[k]-5*b[k]+4*c[k]-d[k])*f*f+(3*b[k]-a[k]-3*c[k]+d[k])*f*f*f))};
 let L=0,o=at(0);const B=new Float32Array(N).fill(-99);let last=0;
 for(let i=0;i<=n;i++){const t=i/n,q=at(t),e=at(Math.min(1,t+.002)),b=at(Math.max(0,t-.002));L+=Math.hypot(q[0]-o[0],q[1]-o[1]);o=q;const R=rad(t),zz=z(t),tx=e[0]-b[0],ty=e[1]-b[1],tl=Math.hypot(tx,ty);
  const X=(q[0]-X0)*S,Y=(q[1]-Y0)*S,RR=R*S;for(let y=Math.max(0,Y-RR|0);y<=Math.min(H-1,Y+RR);y++)for(let x=Math.max(0,X-RR|0);x<=Math.min(W-1,X+RR);x++){const ux=(x-X)/S,uy=(y-Y)/S,dd=ux*ux+uy*uy;if(dd>R*R)continue;const h=zz+Math.sqrt(R*R-dd)*.95,k=y*W+x;
   if(h>Z[k]){const al=(ux*tx+uy*ty)/tl,ac=(-ux*ty+uy*tx)/tl/R,s=L+al,as=Math.asin(Math.max(-1,Math.min(1,ac)))/1.5708;Z[k]=h;MT[k]=m;
    let sc;if(as>.42){const f=(s/1.7)%1;sc=.34*Math.min(1,Math.min(f,1-f)*7)}else{const u=s/2.3,v=as*4.6,a1=(u+v)%1,b1=(u-v+100)%1;sc=.42*Math.min(1,Math.min(a1,1-a1,b1,1-b1)*4.5)}PH[k]=sc*Math.min(1,R/5)}}}
 for(let k=0;k<N;k++)if(PH[k]){Z[k]+=PH[k];PH[k]=0}}
const MATS={1:{a:[.80,.46,.10],me:1},2:{a:[.55,.60,.68],me:1},3:{a:[.58,.27,.085],me:1},4:{a:[.045,.038,.04],me:0,g:.35},5:{a:[.86,.79,.64],me:0,g:.3},6:{a:[.02,.012,.012],me:0,g:1.2},7:{a:[.42,.02,.02],me:0,g:.6},8:{a:[.20,.18,.17],me:0,g:.35},9:{a:[0,0,0],me:0,g:1.0},10:{a:[0,0,0],me:0,g:1},11:{a:[1,.72,.12],me:0,g:2},12:{a:[.20,.012,.009],me:0,g:1.1}};
function blur(a,r){const b=new Float32Array(N),c=new Float32Array(N);for(let y=0;y<H;y++){let s=0;for(let x=-r;x<W;x++){if(x+r<W)s+=a[y*W+x+r];if(x-r-1>=0)s-=a[y*W+x-r-1];if(x>=0)b[y*W+x]=s/(2*r+1)}}for(let x=0;x<W;x++){let s=0;for(let y=-r;y<H;y++){if(y+r<H)s+=b[(y+r)*W+x];if(y-r-1>=0)s-=b[(y-r-1)*W+x];if(y>=0)c[y*W+x]=s/(2*r+1)}}return c}
function noise(x,y){const h=(a,b)=>{const s=Math.sin(a*127.1+b*311.7)*43758.5453;return s-Math.floor(s)},i=Math.floor(x),j=Math.floor(y),f=x-i,g=y-j,u=f*f*(3-2*f),v=g*g*(3-2*g);return(h(i,j)*(1-u)+h(i+1,j)*u)*(1-v)+(h(i,j+1)*(1-u)+h(i+1,j+1)*u)*v}
function render(field,field2,q=.86){const M={...MATS,9:{...MATS[9],a:field},10:{...MATS[10],a:field2}};const F=new Float32Array(N);for(let i=0;i<N;i++)F[i]=Z[i]<-50?-3:Z[i];const Zs=blur(blur(F,1),1),A0=CR?blur(blur(F,4),4):null,A1=blur(blur(F,10),10),A2=blur(F,28),img=new ImageData(W,H),o=img.data,nz=v=>{const l=Math.hypot(...v);return v.map(x=>x/l)},Lk=nz([-.55,-.7,.62]);
 for(let i=0;i<N;i++){if(Z[i]<-50)continue;const x=i%W,y=i/W|0;if(!x||!y||x==W-1||y==H-1)continue;const m=M[MT[i]],ux=x/S,uy=y/S,gr=CR?(noise(ux*1.5,uy*1.5)-.5)*.02:(noise(ux*3,uy*3)-.5)*.10+(noise(ux*9,uy*9)-.5)*.07;
  const n=nz([-(Zs[i+1]-Zs[i-1])*S/2*1.0+gr,-(Zs[i+W]-Zs[i-W])*S/2*1.0+gr,1]);
  let sh=1;for(let t=3;t<90;t+=3){const a=x+Lk[0]*t|0,b=y+Lk[1]*t|0;if(a<0||b<0||a>=W||b>=H)break;const dz=Zs[b*W+a]-(Zs[i]+t/S*.75);if(dz>0)sh=Math.min(sh,1-Math.min(1,dz*(CR?.6:1.6)))}
  const cav=CR?Math.max(.16,Math.min(1.22,1-Math.max(-.22,(A0[i]-Zs[i])*1.25))):1,ao=cav*Math.max(.12,Math.min(1.15,1-(A1[i]-Zs[i])*.17-(A2[i]-Zs[i])*.05)),nl=Math.max(0,n[0]*Lk[0]+n[1]*Lk[1]+n[2]*Lk[2])*(.18+.82*sh),R=[2*n[2]*n[0],2*n[2]*n[1],2*n[2]*n[2]-1];let c;
  const sp=e=>Math.pow(Math.max(0,R[0]*Lk[0]+R[1]*Lk[1]+R[2]*Lk[2]),e)*(.15+.85*sh);const pat=CR?.96+.08*noise(ux*.4,uy*.4):.8+.4*noise(ux*1.3,uy*1.3);
  if(m.me){const up=.5-.5*R[1],e=CR?.06+.58*up*up+.10*Math.exp(-((R[1]-.35)**2)*12):.05+.62*Math.pow(up,3)+.30*Math.exp(-((R[1]-.35)**2)*30)*(R[0]*.4+.6);const cool=Math.max(0,R[0])*Math.max(0,.4+R[1])*(CR?(MT[i]==2?.32:.06):.5);c=m.a.map((a,k)=>a*(e*[1,.93,.85][k]*.85+nl*nl*.55)*pat+a*[1.3,1.2,1][k]*sp(10)*.95+[1.3,1.2,1][k]*sp(55)*.5+cool*[.10,.16,.42][k])}
  else c=m.a.map((a,k)=>a*pat*(nl*1.5+.25)+[1,.95,.85][k]*(m.g*(sp(40)*.55+sp(6)*.10))+Math.max(0,.3-R[1]*.2)*.015*m.g);
  for(let k=0;k<3;k++){let v=c[k]*ao;v=v*(2.51*v+.03)/(v*(2.43*v+.59)+.14);o[i*4+k]=255*Math.pow(Math.min(1,Math.max(0,v)),1/2.2)}o[i*4+3]=255}
 cx.setTransform(1,0,0,1,0,0);cx.putImageData(img,0,0);const s=document.createElement('canvas');s.width=CR?W*.8:W/2;s.height=CR?H*.8:H/2;const k=s.getContext('2d');k.imageSmoothingQuality='high';k.drawImage(cv,0,0,s.width,s.height);return s.toDataURL('image/webp',q)}
const mir=(f)=>{for(const s of[-1,1])f(s)};const mx=(s,x)=>50+s*x;
const E=(x,y,a,b,r=0)=>{const p=new Path2D();p.ellipse(x,y,a,b,r,0,7);return p};
const FIELD={gryffindor:[[.30,.008,.008]],hufflepuff:[[.80,.43,.035]],ravenclaw:[[.015,.045,.24]],slytherin:[[.008,.115,.05]]};

MATS[13]={a:[.80,.74,.60],me:0,g:.35};MATS[14]={a:[.33,.27,.19],me:0,g:.2};MATS[15]={a:[.50,.03,.025],me:0,g:1.1};MATS[16]={a:[.02,.09,.40],me:0,g:1.6};MATS[17]={a:[.02,.26,.10],me:0,g:1.6};MATS[18]={a:[.30,.29,.28],me:0,g:.35};
// flesh: tapered limbs fused with a smooth maximum, so joints swell like muscle
function flesh(limbs,z,m,k=2.2){const B=new Float32Array(N).fill(-99);
 for(const L of limbs){const dz=L.z||0,p=L.p;const T=new Float32Array(N).fill(-99);let bx0=W,bx1=0,by0=H,by1=0;
  for(let i=0;i<p.length-1;i++){const at=(t)=>{const g=j=>p[Math.max(0,Math.min(p.length-1,j))],[a,b,c,d]=[g(i-1),g(i),g(i+1),g(i+2)];return[0,1,2].map(q=>.5*(2*b[q]+(c[q]-a[q])*t+(2*a[q]-5*b[q]+4*c[q]-d[q])*t*t+(3*b[q]-a[q]-3*c[q]+d[q])*t*t*t))};
   for(let t=0;t<=1;t+=.025){const[x,y,R]=at(t),X=(x*TK+TX-X0)*S,Y=(y*TK+TY-Y0)*S,rr=Math.max(.4,R*TK),Q=rr*S;const y0=Math.max(0,Y-Q|0),y1=Math.min(H-1,Y+Q|0),x0=Math.max(0,X-Q|0),x1=Math.min(W-1,X+Q|0);bx0=Math.min(bx0,x0);bx1=Math.max(bx1,x1);by0=Math.min(by0,y0);by1=Math.max(by1,y1);
    for(let yy=y0;yy<=y1;yy++)for(let xx=x0;xx<=x1;xx++){const dd=((xx-X)**2+(yy-Y)**2)/S/S;if(dd<rr*rr){const h=dz+Math.sqrt(rr*rr-dd)*.8,j=yy*W+xx;if(h>T[j])T[j]=h}}}}
  for(let y=by0;y<=by1;y++)for(let x=bx0;x<=bx1;x++){const j=y*W+x;if(T[j]>-90){if(B[j]<-90)B[j]=T[j];else{const h=Math.max(k-Math.abs(B[j]-T[j]),0)/k;B[j]=Math.max(B[j],T[j])+h*h*k*.25}}}}
 for(let j=0;j<N;j++)if(B[j]>-90){Z[j]=z+B[j];MT[j]=m}}
const claws=(x,y,a,n=4,z=9,m=15,w=2.3)=>{for(let i=0;i<n;i++){const b=a+(i-(n-1)/2)*.42;add(E(x+Math.cos(b)*2.6,y+Math.sin(b)*2.6,1.7,1.5,b),{z:z-.6,r:1.5,d:1.5,m:claws.toe});lock(x+Math.cos(b)*3.6,y+Math.sin(b)*3.6,4.3,w,b,.12,z,m,1.3)}};
const curl=(pts,z,m,r0,r1)=>flesh([{p:pts.map((q,i)=>[q[0],q[1],r0+(r1-r0)*i/(pts.length-1)])}],z,m);

window.seal=()=>{reset();const p=new Path2D();for(let i=0;i<=120;i++){const a=i/120*6.2832,r=50+3.2*Math.sin(a*3+.5)+2.4*Math.sin(a*5+2)+1.2*Math.sin(a*9);p[i?'lineTo':'moveTo'](50+Math.cos(a)*r,58+Math.sin(a)*r)}add(p,{z:0,r:9,d:7,m:12});
 const D=bbox(c=>c.fill(E(50,58,37,37)));for(let i=0;i<N;i++)if(D[i*4+3]>127)Z[i]=4.2;add(E(50,58,37,37),{z:4,r:1,d:.01,m:12});add(E(50,58,34.500,34.500),{z:4.3,r:.8,d:1.1,m:12,sw:1.6});
 add(P('M23 77Q50 90 77 77C76 70 67 69 64 68L56 42C52 31 62 28 70 33 62 21 47 25 43 38L36 67C31 69 24 70 23 77Z'),{z:4.2,r:5,d:4.5,m:12});cut(P('M35 71Q50 78 65 71M44 45Q50 49 57 46M40 57Q50 62 60 57'),1.1,1.2);return render([.4,0,0],[0,0,0],.84)};
window.frame=()=>{reset();const x0=-4,y0=2,x1=104,y1=110,R=new Path2D();R.rect(x0+5,y0+5,x1-x0-10,y1-y0-10);add(R,{z:0,r:2.6,d:2.4,m:1,sw:5.5});cut(R,.9,1.1,6);
 for(const[cx,cy,a]of[[x0+5,y0+5,.785],[x1-5,y0+5,2.356],[x1-5,y1-5,3.927],[x0+5,y1-5,5.498]]){for(const d of[-.62,.62,-.3,.3,0])lock(cx,cy,d?19-Math.abs(d)*6:15,6.5,a+d*1.15,d?Math.sign(d)*-.22:0,2+(1-Math.abs(d)),Math.abs(d)==.3?3:1,2);add(E(cx,cy,5.2,5.2),{z:3.6,r:4,d:3,m:1});add(E(cx,cy,2.7,2.7),{z:5.6,r:2.5,d:1.8,m:7})}return render([0,0,0],[0,0,0],.84)};
