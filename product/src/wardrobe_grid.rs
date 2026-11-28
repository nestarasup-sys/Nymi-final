//! Pixel segmentation subset of original wardrobeGridImage.ts, no destructive edits.
use crate::*;
pub fn extract(r:&Raster,cols:u32)->Result<Vec<Raster>>{
    if !matches!(cols,3|4)||r.w<cols||r.h<3{return Err(bad("grid dimensions"));}
    let(w,h)=(r.w as usize,r.h as usize);let mut data=r.rgba.as_ref().clone();
    let corners=[data[0],data[w-1],data[(h-1)*w],data[h*w-1]].map(u32::to_le_bytes);
    if corners.iter().all(|p|p[3]>24){
        let bg:[f64;3]=std::array::from_fn(|i|corners.iter().map(|p|f64::from(p[i])).sum::<f64>()/4.);
        let dist=|p:[u8;4]|(0..3).map(|i|(f64::from(p[i])-bg[i]).powi(2)).sum::<f64>().sqrt();
        let green=bg[1]>bg[0]*1.2&&bg[1]>bg[2]*1.08&&bg[1]>55.;
        if green||corners.iter().all(|p|dist(*p)<=90.){
            for p in &mut data{let mut c=p.to_le_bytes();if c[3]<=24{continue;}
                let factor=if green{let d=f64::from(c[1])-(f64::from(c[0])*1.18).max(f64::from(c[2])*1.08);((28.-d)/20.).clamp(0.,1.)}else{((dist(c)-65.)/47.).clamp(0.,1.)};
                c[3]=(f64::from(c[3])*factor).round()as u8;*p=u32::from_le_bytes(c);
            }
        }
    }
    let ink=(0..h).map(|y|data[y*w..(y+1)*w].iter().filter(|p|**p>>24>56).count()).collect::<Vec<_>>();
    let mut rows=vec![0];let min=(h as f64*0.22).floor()as usize;
    for row in 1..3{let target=(row as f64*h as f64/3.).round()as usize;let span=(h as f64*0.14).round()as usize;let low=(rows[row-1]+min).max(target.saturating_sub(span)).max(1);let high=(h-(3-row)*min).min(target+span).min(h-2);
        let best=(low..=high).min_by_key(|&y|(ink[y-1]+ink[y]+ink[y+1],y.abs_diff(target),y)).unwrap_or(target);rows.push(best);}
    rows.push(h);
    let mut out=vec![];
    for row in 0..3{for col in 0..cols as usize{
        let(left,right)=(col*w/cols as usize,(col+1)*w/cols as usize);let(top,bottom)=(rows[row],rows[row+1]);
        let(mut minx,mut miny,mut maxx,mut maxy)=(right,bottom,0usize,0usize);let mut found=false;
        for y in top..bottom{for x in left..right{if data[y*w+x]>>24>56{found=true;minx=minx.min(x);miny=miny.min(y);maxx=maxx.max(x);maxy=maxy.max(y);}}}
        if found{let rw=maxx-minx+1;let rh=maxy-miny+1;let mut rgba=Vec::with_capacity(rw*rh);for y in miny..=maxy{rgba.extend_from_slice(&data[y*w+minx..=y*w+maxx]);}
            out.push(Raster{w:rw as u32,h:rh as u32,rgba:Arc::new(rgba)});}
    }}Ok(out)
}
pub fn import_torso_grid(path:&Path,store:&Store,l:&mut characters::Library,model:&str,cols:u32)->Result<Vec<String>>{
    let m=l.models.get(model).ok_or_else(||bad("model"))?;let torso=m.bones.iter().find(|b|["tronco","corpo","torso","chest","peito"].iter().any(|n|b.name.to_lowercase().contains(n))).ok_or_else(||bad("torso missing"))?.clone();
    let source=decode(&read_bounded(path,MAX_ASSET)?)?;let pieces=extract(&source,cols)?;let mut result=vec![];
    for (i,r) in pieces.into_iter().enumerate(){let mut bytes=Vec::with_capacity(r.rgba.len()*4);for p in r.rgba.iter(){bytes.extend(p.to_le_bytes());}
        let im=image::RgbaImage::from_raw(r.w,r.h,bytes).ok_or_else(||bad("grid raster"))?;let mut b=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im).write_to(&mut b,image::ImageFormat::Png)?;
        let w=f64::from(r.w);let h=f64::from(r.h);let [x,y,bw,bh]=torso.rect;
        result.push(l.publish_component(characters::Component{name:format!("Roupa tronco {:02}",i+1),category:"roupa".into(),model:model.into(),bone:torso.id.clone(),image:store.put(&b.into_inner())?,rect:[-w/2.,-h/2.,w,h],layer:torso.layer+1,transform:characters::Transform{x:x+bw/2.,y:y+bh/2.,..Default::default()}})?);
    }Ok(result)
}
#[cfg(test)]mod tests{use super::*;
    #[test]fn green_grid_crop(){let mut v=vec![u32::from_le_bytes([0,255,0,255]);90*90];for row in 0..3{for col in 0..3{for y in 0..8{for x in 0..12{v[(row*30+10+y)*90+col*30+7+x]=u32::from_le_bytes([200,30,40,255]);}}}}
        let a=extract(&Raster{w:90,h:90,rgba:Arc::new(v)},3).unwrap();assert_eq!(a.len(),9);assert!(a.iter().all(|r|r.w==12&&r.h==8&&r.rgba.iter().all(|p|p.to_le_bytes()==[200,30,40,255])));
    }
}
