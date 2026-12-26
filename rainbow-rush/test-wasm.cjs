const fs=require('node:fs'),assert=require('node:assert')
const bin=fs.readFileSync('rainbow-rush/stage/game.wasm')
const mod=new WebAssembly.Module(bin)
assert.deepEqual(WebAssembly.Module.imports(mod),[])
const game=new WebAssembly.Instance(mod,{}).exports
const ptr=game.init(5,0)

let header=new Uint32Array(game.memory.buffer,ptr,32)
let u=new Uint32Array(game.memory.buffer,header[2],32)
let f=new Float32Array(game.memory.buffer,header[2],32)
u.set([1280,720,0,4])
function tick(x=0,y=0){
 for(const i of [5,7,9,11,13,16,19,23,27,30]) header[i]=0
 f[10]=x;f[11]=y;u[13]=x?257:0
 const res=game.step(16.66)
 if(header.length===0){header=new Uint32Array(game.memory.buffer,ptr,32);u=new Uint32Array(game.memory.buffer,header[2],32);f=new Float32Array(game.memory.buffer,header[2],32)}
 return res
}
tick()
assert(header[5]>0)
tick(640,450)
for(let i=0;i<20;i++)tick()
assert(tick(640,615)&4)
assert.equal(game.write_save(),header[21])
assert.equal(header[21],500)
const saved=new Uint32Array(game.memory.buffer,header[20],header[21]/4)
saved[5]=85; saved[6]=10000
assert.equal(game.load_save(header[21]),1)
assert.equal(game.write_save(),header[21])
assert.equal(saved[5],85)
assert.equal(saved[6],10000)
assert.equal(game.load_save(20),1)
game.write_save()
assert.equal(saved[5],0)
assert.equal(game.load_save(15),0)
u[4]=1
let maxDraw=0,maxHud=0
let t=performance.now()
for(let i=0;i<1800;i++){
 u[6]=i%51===34?16:0
 tick()
 maxDraw=Math.max(maxDraw,header[9]); maxHud=Math.max(maxHud,header[11])
}
console.log("ms per tick (WASM only)",(performance.now()-t)/1800,"draws",maxDraw,"HUD bytes",maxHud,"WASM memory",game.memory.buffer.byteLength)
assert(maxDraw>100&&maxDraw<800)
assert(maxHud>0&&maxHud<100000)
u[3]=256
assert.equal(tick()&1,0)


