"""Bake crossed depth slices from photogrammetry. Each group keeps the original width/height."""
from geometry import Model, SRC
import moderngl, numpy as np, math
from PIL import Image
import cv2, sys, gc, json

def gl():
    ctx=moderngl.create_standalone_context()
    pg=ctx.program(vertex_shader="""
    #version 330
    in vec3 position, normal;
    in vec2 uv;
    uniform vec3 base;
    uniform vec2 size;
    uniform mat3 turn;
    out vec2 tex;
    out vec3 n;
    out vec3 p;
    void main(){
        tex=uv; n=turn*normal;
        p=(turn*(position-base))/size.xyx;
        gl_Position=vec4(p.x*2.,p.y*2.-1.,-p.z,1.);
    }
    """,fragment_shader="""
    #version 330
    in vec3 n;
    in vec2 tex;
    in vec3 p;
    uniform sampler2D diff;
    uniform vec2 clipZ;
    layout(location=0) out vec4 result;
    layout(location=1) out vec4 slope;
    void main(){
        if(p.z<clipZ.x||p.z>=clipZ.y)discard;
        vec4 c=texture(diff,tex); if(c.a<0.36)discard;
        vec3 norm=normalize(n);
        float outward=clamp(length(vec3(p.x,p.y-.66,p.z))*2.55,0.,1.);
        float light=mix(.54,1.,pow(outward,.6))*(.69+.31*smoothstep(.04,.84,p.y));
        result=vec4(c.rgb*light,1.);
        norm=normalize(norm*vec3(.33,.38,.25)+vec3(p.x,p.y-.26,.15+p.z));
        slope=vec4(norm.xy*.5+.5,p.z+.5,1.);
    }
    """)
    return ctx,pg

def bake(name,select=None):
    ctx,pg=gl()
    key=name if not select else name+str(select)
    print('Baking',key,flush=True)
    out=SRC/key
    out.mkdir(exist_ok=True)
    model=Model(SRC/name/'data.gltf')
    names=list(dict.fromkeys(e[0] for e in model.parts))
    if len(names)>1 and 'grass' not in key: model.parts=[e for e in model.parts if e[0]==names[select or 0]]
    if 'grass' in key: model.parts=[e for e in model.parts if e[0] in names[:1]]
    lp=np.min([e[2].min(axis=0) for e in model.parts],axis=0)
    hp=np.max([e[2].max(axis=0) for e in model.parts],axis=0)
    base=(hp+lp)*.5
    base[1]=lp[1]-.01*(hp[1]-lp[1])
    size=max((hp-lp)[[0,2]])*1.04,(hp-lp)[1]*1.025
    print('size:',size,'groups:',names[:4],flush=True)
    (out/'aspect.json').write_text(json.dumps([float(v) for v in size]))
    pg['base'].value=tuple(base)
    pg['size'].value=size
    parts=[]
    for _,mat,p,n,idx,attrs in model.parts:
        m=model.mats[mat]
        tex=model.image(m['pbrMetallicRoughness']['baseColorTexture']['index'])
        if 'alphaMode' in m:tex.putalpha(Image.open(SRC/name/'alpha.png').convert('L').resize(tex.size))
        tu=ctx.texture(tex.size,4,tex.tobytes())
        tu.build_mipmaps()
        xy=attrs['TEXCOORD_0']
        vb=ctx.buffer(np.column_stack((p,n,xy)).astype('f4').tobytes())
        ib=ctx.buffer(idx.astype('u4').tobytes())
        vao=ctx.vertex_array(pg,[(vb,'3f 3f 2f','position','normal','uv')],index_buffer=ib)
        parts.append((vao,tu))
    del model
    ctx.enable(moderngl.DEPTH_TEST)
    w=2048
    fb=ctx.framebuffer([ctx.texture((w,w),4) for _ in range(2)],ctx.depth_renderbuffer((w,w)))
    fb.use()
    for i in [0,1]:
        a=i*math.pi*.5
        pg['turn'].write(np.array([[math.cos(a),0,math.sin(a)],[0,1,0],[-math.sin(a),0,math.cos(a)]],np.float32).tobytes())
        for j,(z0,z1) in enumerate([(-.55,.55),(-.55,-.115),(-.115,.115),(.115,.55)]):
            pg['clipZ'].value=(z0,z1)
            fb.clear()
            for vao,tu in parts:
                tu.use(0);vao.render()
            for k,suff in enumerate(['','_n']):
                px=np.frombuffer(fb.read(components=4,attachment=k),dtype='u1').reshape((w,w,4))[::-1]
                px=cv2.resize(px,(1024,1024),interpolation=cv2.INTER_AREA)
                m=px[:,:,3].astype('f4')/255.
                rgb=(np.minimum(255.,px[:,:,:3]/np.maximum(m[:,:,None],.003))).astype('u1')
                for _ in range(5):
                    mask=(m>0).astype('u1')
                    rgb=np.where(mask[:,:,None]>0,rgb,cv2.dilate(rgb,np.ones((3,3),np.uint8)))
                    m=cv2.dilate(m,np.ones((3,3),np.uint8))
                px[:,:,:3]=rgb
                Image.fromarray(px).save(out/f'leaf{i}_{j}{suff}.png',compress_level=2)
    ctx.release()
    gc.collect()

if __name__=='__main__':
    for key in sys.argv[1:]:
        bake(key)
