@group(0) @binding(0) var<storage, read> params: array<u32>;
@group(0) @binding(1) var<storage, read> sprites: array<u32>;
@group(0) @binding(2) var<storage, read> textures: array<u32>;
@group(0) @binding(3) var<storage, read_write> pixels: array<u32>;
@group(0) @binding(4) var<storage, read> tiles: array<u32>;

fn unpack(p:u32)->vec4<u32> {
    return vec4<u32>(p & 255u,(p>>8u)&255u,(p>>16u)&255u,p>>24u);
}
fn pack(p:vec4<u32>)->u32 {
    return p.x | (p.y<<8u) | (p.z<<16u) | (p.w<<24u);
}
@compute @workgroup_size(8,8)
fn main(@builtin(global_invocation_id) id:vec3<u32>) {
    let width=params[0];
    let height=params[1];
    if id.x>=width || id.y>=height {return;}
    let tw=params[2]; let th=params[3];
    var dst=unpack(params[4]);
    let tile=(id.y/32u)*((width+31u)/32u)+id.x/32u;
    var begin=0u;var end=params[5];let tiled=params[6]!=0u;
    if tiled {begin=tiles[tile];end=tiles[tile+1u];}
    for(var i=begin;i<end;i=i+1u) {
        var idx=i;if tiled {idx=tiles[i];}
        let b=idx*6u;
        let x=bitcast<i32>(sprites[b]);
        let y=bitcast<i32>(sprites[b+1u]);
        let rw=sprites[b+2u]; let rh=sprites[b+3u];
        let dx=i32(id.x)-x; let dy=i32(id.y)-y;
        if dx>=0 && dy>=0 && dx<i32(rw) && dy<i32(rh) {
            var sx=u32(dx)*tw/rw;
            let sy=u32(dy)*th/rh;
            if sprites[b+5u]!=0u {sx=tw-1u-sx;}
            let src=unpack(textures[sprites[b+4u]*tw*th+sy*tw+sx]);
            dst=src+(dst*(255u-src.w)+vec4<u32>(127u))/255u;
        }
    }
    pixels[id.y*width+id.x]=pack(dst);
}
