// Vector source for the Iris HUD atlas. Run with build_ui.py.
async (src) => {
 const face = new FontFace('Lilita','url('+src+')')
 document.fonts.add(await face.load())
 const canvas=document.createElement('canvas')
 canvas.width=2048;canvas.height=2560
 const c=canvas.getContext('2d')
 c.lineJoin=c.lineCap='round'
 const ink='#20154e'
 const gradient=(y,h,...list)=>{
    let g=c.createLinearGradient(0,y,0,y+h)
    list.forEach((v,i)=>g.addColorStop(i/(list.length-1),v))
    return g
 }
 function shape(f,s,l=3){
    if(f){c.fillStyle=f;c.fill()}
    if(s){c.strokeStyle=s;c.lineWidth=l;c.stroke()}
 }
 function box(x,y,w,h,r,...args){c.beginPath();c.roundRect(x,y,w,h,r);shape(...args)}
 function dot(x,y,r,...args){c.beginPath();c.arc(x,y,r,0,Math.PI*2);shape(...args)}
 function path(pts,...args){c.beginPath();for(let i=0;i<pts.length;i+=2)c.lineTo(pts[i],pts[i+1]);shape(...args)}
 function star(x,y,r,n=5){
    const pts=[]
    for(let i=0;i<=n*2;i++){
      const a=i*Math.PI/n,t=i%2?r*.54:r
      pts.push(x+t*Math.sin(a),y-t*Math.cos(a))
    }
    path(pts,gradient(y-r,r*2,'#fffba1','#ffdf1e','#ff9e14'),ink,r*.15)
    
 }
 c.textAlign='center'
 const colors=[['#ff9390','#ff384e','#d92059'],['#ffcc6c','#ff8313','#f54c21'],['#ffff8b','#ffdd18','#ffa619'],['#c6fb62','#65ed32','#00b975'],['#82fffd','#04e4f2','#049ccb'],['#98c9ff','#4384ff','#5951ee'],['#f5a2ff','#d855fc','#9033ec']]
 const letters=[]
 function word(str,y,size,width){
    c.font=size+'px Lilita'
    const a=Array.from(str).map(ch=>c.measureText(ch).width-5)
    let offset=0,total=a.reduce((x,v)=>x+v)
    a.forEach((w,i)=>{
      const pos=(offset+w/2)/total-.5
      letters.push({ch:str[i],x:768+pos*width,y:y+pos*pos*240-65*pos,rot:pos*.43-.057,size,sx:width/total,col:str==='RUSH'?['#fff','#fff','#acdeff']:colors[i]})
      offset+=w
    })
 }
 word('RAINBOW',280,312,1360)
 word('RUSH',557,376,1020)
 for(const [dy,w,col] of [[36,72,'#fff'],[0,72,'#fff'],[36,55,ink],[0,55,ink],[18,29,'#5334a4'],[0,28,ink],[0,12,ink],[0,0,null]]){
    for(const l of letters){
      c.save();c.translate(l.x,l.y+dy);c.rotate(l.rot);c.scale(l.sx,1)
      c.font=l.size+'px Lilita'
      if(w){
        c.lineWidth=w;c.strokeStyle=col;c.strokeText(l.ch,0,0)
        c.fillStyle=col;c.fillText(l.ch,0,0)
      } else {
        c.fillStyle=gradient(-l.size*.66,l.size*.7,...l.col);c.fillText(l.ch,0,0)
        c.save();c.beginPath();c.rect(-180,-l.size*.9,360,l.size*.44);c.clip();c.fillStyle='#ffffff36';c.fillText(l.ch,0,0);c.restore()
      }
      c.restore()
    }
 }
 star(137,470,72);star(1404,400,69)
 const palette=[['#fff994','#ffcf22','#ff9f0c','#e46b05'],['#c89aff','#9351ff','#7133eb','#4920ad'],['#fff','#fff','#d7ecff','#96c5f6'],['#75faff','#20ddeb','#07abc9','#066cba'],['#4b4493','#302764','#261b54','#1b134a'],['#caff8e','#80ea34','#41c751','#149578']]
 for(let i=0;i<6;i++){
   c.save();c.translate(i%3*650,710+Math.floor(i/3)*180)
   let [a,b,d,e]=palette[i], r=57
   box(8,19,624,149,r,e,ink,12)
   box(8,7,624,144,r,gradient(8,138,a,b,d),ink,11)
   box(17,14,606,130,r-9,null,'#ffffff70',6)
   box(56,19,86,8,4,'#ffffff95')
   dot(156,23,4,'#ffffffaa')
   c.restore()
 }
 for(let i=0;i<6;i++) {
   let [a,b,d,e]=palette[i],x=12+i*186
   box(x,2382,159,153,59,e,ink,12)
   box(x,2370,159,148,59,gradient(2370,140,a,b,d),ink,11)
   box(x+8,2378,143,132,51,null,'#ffffff77',5)
 }
 // Pictograms, each 120 px on a 128 px grid
 for(let i=0;i<16;i++){
   c.save();c.translate(60+i*128,1128)
   let k=ink, white='#ffffff'
   const stroke=(pts,w=12,col=k)=>path(pts,null,col,w)
   function person(x,y,s,col){
     c.save();c.translate(x,y);c.scale(s,s)
     c.beginPath();c.moveTo(-44,36);c.bezierCurveTo(-44,-14,44,-14,44,36);c.quadraticCurveTo(44,46,34,46);c.lineTo(-34,46);c.quadraticCurveTo(-44,46,-44,36);shape(col)
     dot(0,-25,24,col)
     c.restore()
   }
   if(i===0)person(0,0,1,k)
   if(i===1){person(20,-2,.78,white);person(-15,3,.94,'#813ef1');person(-19,7,.82,white)}
   if(i===2||i===3)stroke([-9,-24,14,0,-9,24],14,i===2?k:white)
   if(i===4||i===5){
      path([-45,-14,-30,-14,-12,-30,-7,-30,-7,30,-12,30,-30,14,-45,14,-45,-14],k,k,5)
      if(i===4)for(let r of [20,39]){c.beginPath();c.arc(-6,0,r,-.8,.8);shape(null,k,9)}
      else {stroke([12,-12,36,12],9);stroke([12,12,36,-12],9)}
   }
   if(i===6){c.font='92px Lilita';c.fillStyle=k;c.fillText('?',0,32)}
   if(i===7){stroke([30,0,-31,0]);stroke([-6,-25,-31,0,-6,25])}
   if(i===8){for(let x of [-16,16])box(x-9,-30,18,60,7,k)}
   if(i===9)for(let x of [-29,0,29])dot(x,0,9,k)
   if(i===10){stroke([-28,3,-7,24,30,-22],15)}
   if(i===11)star(0,0,44)
   for(let j=12;j<=15;j++)if(i===j){
      c.rotate((i-12)*Math.PI/2)
      path([0,-34,33,1,13,1,13,31,-13,31,-13,1,-33,1,0,-34],k,k,6)
   }
   c.restore()
 }
 // Look-back control, over the unused space beside the square buttons.
 c.save()
 c.translate(1230,2450)
 c.beginPath()
 c.moveTo(-48,0)
 c.bezierCurveTo(-22,-42,22,-42,48,0)
 c.bezierCurveTo(22,42,-22,42,-48,0)
 shape('white',ink,9)
 dot(0,0,20,ink)
 dot(-6,-7,6,'white')
 c.restore()
 // Airborne runner, arms stretched forward and feet trailing behind.
 c.save()
 c.translate(1410,2454)
 c.rotate(-0.15)
 path([-89,-16,-55,-16],null,'white',7)
 path([-82,-32,-36,-32],null,'white',6)
 path([-80,17,-43,3,-22,4],null,ink,13)
 path([-61,29,-26,14,-4,10],null,ink,13)
 path([-28,9,10,1],null,ink,25)
 path([4,7,33,16,80,7],null,ink,14)
 dot(34,-14,18,ink)
 dot(41,-17,4,'white')
 c.restore()
 // Glass thumbstick with a high-contrast rim and four small direction marks.
 c.save()
 c.translate(1617,2453)
 dot(0,0,90,'#231643b5',ink,7)
 dot(0,0,84,null,'#ffffffcd',4)
 dot(0,0,57,'#7367ca52','#ede8ff6e',3)
 for(let i=0;i<4;i++){
    path([-10,-65,0,-75,10,-65],null,'#ffffff',6)
    c.rotate(Math.PI*0.5)
 }
 c.restore()
 c.save()
 c.translate(1820,2450)
 dot(0,0,83,ink)
 dot(0,-3,74,gradient(-79,148,'#ffffff','#affcff','#13bdda'),'white',6)
 dot(0,-1,48,gradient(-52,95,'#54ffff','#11c9ed','#1686cc'),ink,5)
 dot(-14,-21,12,'#ffffffaf')
 c.restore()
 // White and dark labels.
 c.font='82px Lilita';c.fillStyle='white'
 const chars='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 !?.,:…-/+()ÄÖÜäöüß&’'
 const widths=[]
 Array.from(chars).forEach((ch,i)=>{
   c.fillStyle='white'
   c.fillText(ch,i%20*102+51,1224+Math.floor(i/20)*110+83)
   c.fillStyle=ink
   c.fillText(ch,i%20*102+51,1794+Math.floor(i/20)*110+83)
   widths.push(Math.round(c.measureText(ch).width))
 })
 return [canvas.toDataURL(),chars,widths]
}
