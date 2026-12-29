#!/usr/bin/env python3
"""The first rule of CHANNEL_CHECK.md for changing the drawing method: 24 candidates
on five places, checked on five others. Not adopted; kept so its figures can be repeated.
Needs `scripts/fetch.py hydro` and the prepared town grids.
"""
import array
import json
import math
import channel_check as c
from prepare import TOWNS_GRIDS, towns_work
T=(10,5,2,1,0.5,0.2); H=(None,0,2,5)
TUNE=[("antofagasta","TOCOPILLA"),("coquimbo","COQUIMBO"),("coquimbo","LA SERENA"),("atacama","TIERRA AMARILLA"),("antofagasta","ANTOFAGASTA")]
CHECK=[("coquimbo","QUEBRADA DE TALCA"),("coquimbo","PANGUECILLO"),("coquimbo","CALETA HORNOS"),("atacama","HUASCO BAJO"),("coquimbo","RIVADAVIA")]
def load(region):
    west,_,east,north,_=TOWNS_GRIDS[region]; width=(east-west)//90
    k=array.array("f"); k.frombytes((towns_work(region)/"km2.bin").read_bytes())
    z=array.array("f"); z.frombytes((towns_work(region)/"dem.bin").read_bytes())
    return west,north,width,k,z,c.official(region)
def place(region,name):
    west,north,width,km2,z,raster=cache.setdefault(region,load(region))
    folder="maps" if region=="atacama" else f"maps-{region}"
    found=[p for p in (c.TOWNS/folder).glob("*/meta.json") if json.loads(p.read_text())["place"]==name]
    assert len(found)==1,(name,found)
    m=json.loads(found[0].read_text()); nx,ny=m["nx"],m["ny"]; i0=(m["west_m"]-west)//90; j0=(north-m["north_m"])//90
    at=lambda x,y:(j0+y)*width+i0+x
    cells=[(x,y) for y in range(ny) for x in range(nx)]
    b=(found[0].parent/"blocks.u8").read_bytes()
    area=c.grow({(x,y) for x,y in cells if b[y*nx+x]},500)&set(cells)
    mapped={p for p in cells if raster[at(*p)]}
    big={p for p in cells if km2[at(*p)]>=10}
    steps=sorted(c.offsets(500),key=lambda s:math.hypot(*s))
    rise={}
    for x,y in cells:
        best=None; d0=None
        for i,j in steps:
            d=math.hypot(i,j)
            if best is not None and d>d0: break
            q=(x+i,y+j)
            if q in big:
                if best is None: best,d0=z[at(*q)],d
                else: best=min(best,z[at(*q)])
        if best is not None: rise[x,y]=z[at(x,y)]-best
    return cells,area,mapped,{t:{p for p in cells if km2[at(*p)]>=t} for t in T},rise
cache={}
def score(data,t,h):
    miss=extra=match=cov=near=size=0
    for cells,area,mapped,lines,rise in data:
        floor=set() if h is None else {p for p,r in rise.items() if r<=h}
        shown=lines[t]|floor
        grown=c.grow(shown,200)
        theirs=c.channels(mapped&area); ours=c.channels(lines[t]&area)
        gm=c.grow(mapped,200)
        a=sum(c.mostly_near(g,grown) for g in theirs); cov+=a; miss+=len(theirs)-a
        b=sum(c.mostly_near(g,gm) for g in ours); match+=b; extra+=len(ours)-b
        near+=len(grown&area); size+=len(area)
    return dict(t=t,h=h,covered=cov,missing=miss,match=match,extra=extra,share=near/size)
if __name__=="__main__":
    data=[place(*p) for p in TUNE]
    res=[score(data,t,h) for t in T for h in H]
    for r in res: print(r)
    ok=[r for r in res if r["share"]<=0.5]
    best=min(ok,key=lambda r:(r["missing"],r["share"],-r["t"],-1 if r["h"] is None else r["h"]))
    print("CHOSEN",best)
    d=[place(*p) for p in CHECK]
    print("check today ",score(d,10,None)); print("check chosen",score(d,best["t"],best["h"]))
