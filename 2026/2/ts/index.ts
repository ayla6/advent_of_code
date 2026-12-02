const i = (await Bun.file("../input.txt").text()).trim().split("");
let m = {}
"roygbv".split("").forEach((v,k)=>{m[v]=k-1})
const d = (f,t)=>{
  let r = m[t]-m[f]
  if (m[t] < m[f]) {r+=6}
  return r||6
}
console.log(i.reduce((a,v)=>[a[0]+d(a[1],v),v],[0,"r"])[0])
let q = {}
i.forEach((v)=>q[v]=(q[v]||0)+1)
const r = "rvbgyo".split("").reduce((s,v)=>s+v.repeat(q[v]),"").split("")
console.log(r.reduce((a,v)=>[a[0]+d(a[1],v),v],[0,"r"])[0])
