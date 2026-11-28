"""Laboratory motion primitives; compare with the legacy oracle before integrating."""
import math


def ease(t):
    t=max(0.0,min(1.0,t))
    return t*t*(3-2*t)


def angle(a,b,t):
    return a+(((b-a+180)%360)-180)*t


def pivot_part(a,b,t):
    def lerp(x,y):return x+(y-x)*t
    def local(p):
        theta=-math.radians(p['rotation']); dx=p['x']+p['width']/2-p['jointAnchor']['x'];dy=p['y']+p['height']/2-p['jointAnchor']['y']
        return ((dx*math.cos(theta)-dy*math.sin(theta))/p['width'],(dx*math.sin(theta)+dy*math.cos(theta))/p['height'])
    if any(not math.isfinite(p[k]) for p in (a,b) for k in ('x','y','width','height','rotation')) or any(p[k]<=0 for p in (a,b) for k in ('width','height')):
        raise ValueError('invalid part geometry')
    w,h=lerp(a['width'],b['width']),lerp(a['height'],b['height']); rotation=angle(a['rotation'],b['rotation'],t)
    ax,ay=local(a); bx,by=local(b);ox,oy=lerp(ax,bx),lerp(ay,by)
    anchor={k:lerp(a['jointAnchor'][k],b['jointAnchor'][k]) for k in ('x','y')};theta=math.radians(rotation)
    return {'width':w,'height':h,'rotation':rotation,'jointAnchor':anchor,
            'x':anchor['x']+ox*w*math.cos(theta)-oy*h*math.sin(theta)-w/2,
            'y':anchor['y']+ox*w*math.sin(theta)+oy*h*math.cos(theta)-h/2}
