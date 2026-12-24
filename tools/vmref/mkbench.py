# Adds benchmark functions, assembled by hand, to a progs.dat: mkbench.py PROGS PR_COMP_H OUT
import struct,sys
src,comp,out=sys.argv[1:4]
d=bytearray(open(src,'rb').read()); H=list(struct.unpack('<15i',d[:60]))
ops=[l.strip().strip(',').split('=')[0].strip()[3:] for l in open(comp) if l.strip().startswith('OP_')]
O={n:i for i,n in enumerate(ops)}
def lump(i,n,sz): return d[H[i]:H[i]+H[n]*sz]
st=lump(2,3,8); gd=lump(4,5,8); fd=lump(6,7,8); fn=lump(8,9,36); S=lump(10,11,1); G=lump(12,13,4)
S=bytearray(S)
def name(s): o=len(S); S.extend(s.encode()+b'\0'); return o
gn=len(G)//4
def glob(v,k='f'):
    global gn; G.extend(struct.pack('<'+k,v)); gn+=1; return gn-1
def vec(a,b,c): x=glob(a);glob(b);glob(c); return x
flds={}
for i in range(H[7]):
    t,o,s=struct.unpack('<HHi',fd[i*8:i*8+8]); flds[S[s:S.index(0,s)].decode()]=o
F=lambda n:glob(flds[n],'i')
code=[];
def asm(nm,parm_start,locs,parms,body):
    """body: list of (op,a,b,c) or label str; jumps name labels"""
    first=len(st)//8; pos={};i=0
    for x in body:
        if isinstance(x,str): pos[x]=i
        else: i+=1
    i=0
    for x in body:
        if isinstance(x,str): continue
        op,a,b,c=(list(x)+[0,0,0])[:4]
        if isinstance(a,str): a=pos[a]-i
        if isinstance(b,str): b=pos[b]-i
        st.extend(struct.pack('<Hhhh',O[op],a,b,c)); i+=1
    idx=len(fn)//36; sizes=parms+[0]*(8-len(parms))
    fn.extend(struct.pack('<7i8B',first,parm_start,locs,0,name(nm),0,len(parms),*sizes)); return idx
one=glob(1.0); zero=glob(0.0); i_=glob(0.0); n=glob(300000.0); x=glob(0.0); t=glob(0.0); k=glob(0.999); t2=glob(0.0)
t3=vec(0,0,0); va=vec(1,2,3); vb=vec(.1,.2,.3); half=glob(0.5); two=glob(2.0)
asm('b_scalar',gn,0,[],[('STORE_F',zero,i_),('STORE_F',one,x),'L',('LT',i_,n,t),('IFNOT',t,'E'),
  ('MUL_F',x,k,t),('ADD_F',t,one,t),('STORE_F',t,x),('GT',x,two,t2),('IFNOT',t2,'M'),('SUB_F',x,half,t),('STORE_F',t,x),'M',
  ('ADD_F',i_,one,t),('STORE_F',t,i_),('GOTO','L'),'E',('RETURN',x),('DONE',0)])
# fib(n): parm at 3 locals
p=glob(0.0); r=glob(0.0); fnc=glob(0,'i'); a24=glob(24.0)
fi=asm('fib',p,2,[1],[('LT',p,two,t),('IFNOT',t,'R'),('RETURN',p),'R',('SUB_F',p,one,t),('STORE_F',t,4),('CALL1',fnc),('STORE_F',1,r),
  ('SUB_F',p,two,t),('STORE_F',t,4),('CALL1',fnc),('ADD_F',r,1,t),('RETURN',t),('DONE',0)])
struct.pack_into('<i',G,fnc*4,fi)
asm('b_fib',gn,0,[],[('STORE_F',a24,4),('CALL1',fnc),('RETURN',1),('DONE',0)])
org,vel,hp,ang,nxt,flg,ene=map(F,['origin','velocity','health','angles','nextthink','flags','enemy']); v2=vec(0,0,0); pt=glob(0,'i'); t4=vec(0,0,0); t5=glob(0.0)
n2=glob(100000.0); ft=glob(0.1); sixt=glob(16.0)
asm('b_entity',gn,0,[],[('STORE_F',zero,i_),'L',('LT',i_,n2,t),('IFNOT',t,'E'),
  ('LOAD_V',28,org,t3),('LOAD_V',28,vel,t4),('MUL_VF',t4,ft,t4),('ADD_V',t3,t4,t3),('ADDRESS',28,org,pt),('STOREP_V',t3,pt),
  ('LOAD_V',28,org,t3),('MUL_V',t3,vb,t),('LOAD_F',28,hp,t5),('ADD_F',t5,t,t5),('ADDRESS',28,hp,pt),('STOREP_F',t5,pt),
  ('LOAD_F',28,flg,t),('BITAND',t,sixt,t),('IF',t,'S'),('SUB_V',va,t3,t4),('ADDRESS',28,vel,pt),('STOREP_V',t4,pt),'S',
  ('LOAD_ENT',28,ene,t),('NOT_ENT',t,0,t),('IFNOT',t,'Q'),('ADDRESS',28,ang,pt),('STOREP_V',vb,pt),'Q',
  ('ADD_F',i_,one,t),('STORE_F',t,i_),('GOTO','L'),'E',('LOAD_F',28,hp,t),('RETURN',t),('DONE',0)])
fabs=[j for j in range(len(fn)//36) if struct.unpack_from('<i',fn,j*36)[0]==-43][0]; gf=glob(fabs,'i')
asm('b_builtin',gn,0,[],[('STORE_F',zero,i_),'L',('LT',i_,n2,t),('IFNOT',t,'E'),('SUB_F',zero,i_,t),('STORE_F',t,4),('CALL1',gf),('STORE_F',1,x),
  ('ADD_F',i_,one,t),('STORE_F',t,i_),('GOTO','L'),'E',('RETURN',x),('DONE',0)])
out_b=bytearray(60); h=[0]*15; h[0]=6;h[1]=5927
for i,(b,sz) in zip((2,4,6,8,10,12),((st,8),(gd,8),(fd,8),(fn,36),(S,1),(G,4))):
    while len(out_b)%4: out_b.append(0)
    h[i]=len(out_b);h[i+1]=len(b)//sz; out_b+=b
h[14]=H[14]; out_b+=b'\0'*32; struct.pack_into('<15i',out_b,0,*h); open(out,'wb').write(out_b)
