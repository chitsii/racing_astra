// Derive index-only detail levels from the art pack. Keep the same pivots,
// moving parts and material boundaries at every distance.
import { readFileSync, writeFileSync } from 'node:fs'
import { inflateSync, deflateSync } from 'node:zlib'
import { MeshoptSimplifier as simplify } from 'meshoptimizer'
import { fileURLToPath } from 'node:url'

await simplify.ready
const assets = fileURLToPath(new URL('../assets/', import.meta.url))
const ratios = [.32, .112, .032]
function simplifyPart(vertices, indices, level) {
  if (indices.length === 0) return indices
  const pos = new Float32Array(vertices.buffer, vertices.byteOffset, vertices.length / 4)
  const groups = new Map()
  const normals = new Float32Array(vertices.length / 40 * 3)
  for (let i = 0; i < pos.length / 10; i++) {
    normals.set(pos.subarray(i*10+3, i*10+6), i*3)
  }
  for (let i = 0; i < indices.length; i+=3) {
    const v = indices[i]*40
    const k = vertices.readUInt32LE(v+36)
    if (!groups.has(k)) groups.set(k, [])
    groups.get(k).push(indices[i],indices[i+1],indices[i+2])
  }
  const output = new Uint32Array(indices.length)
  let n = 0
  for (const [k, group] of groups) {
    const type = k & 255
    if (level === 2 && (type===25 || type===31)) continue
    const qty = Math.max(3, Math.floor(group.length * ratios[level] / 3)*3)
    const flags = ['Prune', 'Permissive', 'Sparse', 'ErrorAbsolute', 'RegularizeLight']
    const tolerance = [.013, .035, .09][level]
    const weight = [.016, .009, .003][level]
    const [out] = group.length < 84 ? [group] : simplify.simplifyWithAttributes(
      Uint32Array.from(group),pos,10,normals,3,[weight,weight,weight],null,qty,tolerance,flags)
    output.set(out,n)
    n += out.length
  }
  return output.subarray(0,n)
}

for (const name of ['vela','roku','lynx','kestrel','nova','arden','wheels']) {
  const car=inflateSync(readFileSync(assets+name+'.car'))
  const parts=[]
  const counts=[0,0,0,0]
  let offset=0
  for(let part=0;part<11;part++) {
    const vertices=car.readUInt32LE(offset+12)
    const indexCount=car.readUInt32LE(offset+16)
    offset+=20
    const v=car.subarray(offset,offset+vertices*40)
    offset+=vertices*40
    const indices=new Uint32Array(car.buffer,car.byteOffset+offset,indexCount)
    offset+=4*indexCount
    counts[0]+=indices.length/3
    for(let level=0;level<3;level++) {
      const lod=simplifyPart(v,indices,level)
      if(lod.length%3!==0||lod.some(i=>i>=vertices)) throw new Error('invalid geometry')
      const count = Buffer.alloc(4)
      count.writeUInt32LE(lod.length)
      parts.push(count,Buffer.from(lod.buffer,lod.byteOffset,lod.byteLength))
      counts[level+1]+=lod.length/3
    }
  }
  if(offset!==car.length) throw new Error('invalid car')
  console.log(name,counts,'triangles')
  writeFileSync(assets+name+'.lod',deflateSync(Buffer.concat(parts),{level:9}))
}
