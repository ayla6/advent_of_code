const i = (await Bun.file("../input.txt").text()).trim().split("\n")
let p = {}
i.forEach((n)=>{p[n]=(p[n]||0)+1})
console.log(Object.entries(p).sort((a,b)=>b[1]-a[1]).slice(0,3).reduce((a,c)=>a*c[0],1))
console.log(Object.entries(p).sort((a,b)=>a[1]-b[1]).slice(0,3).reduce((a,c)=>a*c[0],1))
