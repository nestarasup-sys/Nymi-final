@group(0) @binding(0) var<storage,read> p:array<u32>;
@group(0) @binding(1) var<storage,read> cmds:array<u32>;
@group(0) @binding(2) var<storage,read> tex:array<u32>;
@group(0) @binding(3) var<storage,read_write> pixels:array<u32>;
@group(0) @binding(4) var<storage,read> tiles:array<u32>;
fn unpack(v:u32)->vec4<u32>{return vec4<u32>(v&255u,(v>>8u)&255u,(v>>16u)&255u,v>>24u);}
fn pack(v:vec4<u32>)->u32{return v.x|(v.y<<8u)|(v.z<<16u)|(v.w<<24u);}
fn mul(v:vec4<u32>,a:u32)->vec4<u32>{return (v*a+vec4<u32>(127u))/255u;}
@compute @workgroup_size(8,8)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
    let w=p[0];let h=p[1];if id.x>=w||id.y>=h{return;}
    let aw=p[2];let stride=aw*p[3];var dst=unpack(p[4]);
    let tile=id.y/32u*((w+31u)/32u)+id.x/32u;
    for(var i=tiles[tile];i<tiles[tile+1u];i=i+1u){
        let b=tiles[i]*17u;
        if id.x<cmds[b]||id.y<cmds[b+1u]||id.x>=cmds[b+2u]||id.y>=cmds[b+3u]{continue;}
        let x=i32(id.x);let y=i32(id.y);
        let u=bitcast<i32>(cmds[b+4u])*x+bitcast<i32>(cmds[b+5u])*y+bitcast<i32>(cmds[b+8u]);
        let v=bitcast<i32>(cmds[b+6u])*x+bitcast<i32>(cmds[b+7u])*y+bitcast<i32>(cmds[b+9u]);
        if u<0||v<0||u>=65536||v>=65536{continue;}
        let sx=cmds[b+10u]+u32(u)*cmds[b+12u]/65536u;
        let sy=cmds[b+11u]+u32(v)*cmds[b+13u]/65536u;
        let at=sy*aw+sx;
        var src=unpack(tex[cmds[b+14u]*stride+at]);
        if cmds[b+15u]!=0xffffffffu{src=mul(src,tex[cmds[b+15u]*stride+at]>>24u);}
        src=mul(src,cmds[b+16u]);dst=src+mul(dst,255u-src.w);
    }
    pixels[id.y*w+id.x]=pack(dst);
}
