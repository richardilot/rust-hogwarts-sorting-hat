import{open,save}from'./lib.mjs';const[b,g]=await open('props.html');let tot=0;const J=async(n,o,w,h,q=.8)=>{const l=save(`img/${n}.webp`,await g.evaluate((o,w,h,q)=>shoot(o,w,h,q),o,w,h,q));tot+=l};
const S={kind:0,hair:0,pose:0,ph:0,skin:0,house:0,X0:-1,X1:1,Y0:-.15,Y1:2.25};
const PO=[1,2,3,2,1,3],sk=[0,2,0,1,0,2];
for(let i=0;i<6;i++){await J('s'+i,{...S,hair:i,skin:sk[i]},260,312);for(const ph of[-1,1])await J(`c${i}${ph>0?1:0}`,{...S,hair:i,skin:sk[i],pose:PO[i],ph:PO[i]==2?(ph+1)/2:ph},260,312)}
for(let h=0;h<4;h++)for(const ph of[-1,1])await J(`k${h}${ph>0?1:0}`,{...S,kind:1,pose:3,ph,house:h},260,312);
await J('stool',{...S,kind:2,X0:-1.1,X1:1.1,Y0:-.3,Y1:1.4},400,309);await J('candle',{...S,kind:3,X0:-.2,X1:.2,Y0:-.06,Y1:1.18},60,186);console.log('total',tot);await b.close();
