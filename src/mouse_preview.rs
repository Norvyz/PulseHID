//! Lightweight procedural mouse preview. No image assets or GPU setup.
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape { Classic, Gaming, Ergonomic }

type Point = [f32; 3];
type Color = (u8, u8, u8);
const SIDES: usize = 20;
const LEN: usize = 10;
// Along the mouse from front (buttons) to back (palm).
const Z: [f32; LEN] = [-1.20,-1.13,-0.94,-0.72,-0.45,-0.16,0.14,0.48,0.83,1.03];

impl Shape {
    // (half width, offset towards the right, roof height, roof lean)
    fn stations(self) -> [(f32,f32,f32,f32);LEN] {
        match self {
            Self::Classic => [
                (0.16,0.0,0.18,0.0),(0.40,0.0,0.25,0.0),(0.55,0.0,0.31,0.0),
                (0.59,0.0,0.40,0.0),(0.59,0.0,0.50,0.0),(0.61,0.0,0.61,0.0),
                (0.64,0.0,0.69,0.0),(0.62,0.0,0.66,0.0),(0.48,0.0,0.49,0.0),(0.10,0.0,0.19,0.0),
            ],
            Self::Gaming => [
                (0.25,0.0,0.17,0.0),(0.53,0.0,0.25,0.0),(0.61,0.0,0.31,0.0),
                (0.57,0.0,0.36,0.0),(0.49,0.0,0.42,0.0),(0.48,0.0,0.50,0.0),
                (0.58,0.0,0.58,0.0),(0.66,0.0,0.60,0.0),(0.51,0.0,0.44,0.0),(0.10,0.0,0.17,0.0),
            ],
            Self::Ergonomic => [
                (0.20,0.03,0.20,0.03),(0.44,0.06,0.29,0.08),(0.57,0.07,0.37,0.13),
                (0.59,0.04,0.47,0.21),(0.65,-0.07,0.58,0.28),(0.73,-0.13,0.73,0.34),
                (0.73,-0.09,0.81,0.32),(0.70,0.0,0.74,0.24),(0.54,0.0,0.53,0.16),(0.12,0.0,0.23,0.03),
            ],
        }
    }
    fn shell(self)->Color { match self {
        Self::Classic=>(137,155,183),Self::Gaming=>(91,109,153),Self::Ergonomic=>(117,144,164),
    } }
    fn accent(self)->Color { match self {
        Self::Classic=>(145,181,230),Self::Gaming=>(124,104,245),Self::Ergonomic=>(87,186,196),
    } }
}

/// Paints convex projected polygons, back to front. Angle is in radians.
/// The rectangle is (left, top, width, height) in the caller's drawing units.
pub fn draw(shape:Shape, angle:f32, rect:(i32,i32,i32,i32), mut paint:impl FnMut(&[(i32,i32)],Color)) {
    let (x,y,w,h)=rect;
    if w<12 || h<12 || !angle.is_finite() {return;}
    let scale=((w as f32)/3.05).min((h as f32)/2.15);
    let cx=x as f32+w as f32*0.50;
    let cy=y as f32+h as f32*0.54;
    let (sin,cos)=angle.sin_cos();
    let project=|[px,py,pz]:Point| -> Point {
        let z=cos*pz-sin*px;
        [cos*px+sin*pz, 0.77*py-0.638*z, 0.638*py+0.77*z]
    };
    let to_screen=|p:Point| ((cx+scale*p[0]).round() as i32, (cy-scale*p[1]).round() as i32);

    // A soft-looking, screen-aligned two-tone grounding shadow.
    for (rx,ry,color) in [(0.99,0.15,(12,17,28)),(0.83,0.10,(9,13,22))] {
        let shadow:[(i32,i32);16]=std::array::from_fn(|i| {
            let a=i as f32*TAU/16.0;
            to_screen([rx*a.cos(), -0.40+ry*a.sin(),0.0])
        });
        paint(&shadow,color);
    }

    struct Face { poly:[Point;4], depth:f32, color:Color }
    let mut faces=Vec::with_capacity(160);
    let mut add=|p:[Point;4],base:Color| {
        let q=p.map(project);
        let [a,b,c,_]=q;
        let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];
        let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];
        let normal=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
        if normal[2]<=0.00001 {return;}
        let len=(normal[0]*normal[0]+normal[1]*normal[1]+normal[2]*normal[2]).sqrt();
        let diffuse=((-0.49*normal[0]+0.73*normal[1]+0.48*normal[2])/len).max(0.0);
        let f=0.60+0.56*diffuse;
        let shade=|n:u8| (n as f32*f).min(255.0) as u8;
        faces.push(Face { poly:q, depth:q.iter().map(|p|p[2]).sum::<f32>()*0.25,
            color:(shade(base.0),shade(base.1),shade(base.2)) });
    };
    let stations=shape.stations();
    let ring=|j:usize, phi:f32| -> Point {
        let (w,off,top,lean)=stations[j];
        let (s,c)=phi.sin_cos();
        let x=off+w*c+lean*0.23*s.max(0.0);
        let y=if s>=0.0 {0.14+(top-0.14)*s+0.14*lean*c*s}
            else {0.14+0.13*s};
        [x,y,Z[j]]
    };
    // Use the same mesh for body, clickable button split, and accent side band.
    let mesh:[[Point;SIDES];LEN]=std::array::from_fn(|j|
        std::array::from_fn(|i|ring(j, i as f32*TAU/SIDES as f32)));
    for j in 0..LEN-1 {
        for i in 0..SIDES {
            let n=(i+1)%SIDES;
            let color=if i<SIDES/2 {
                if j<5 && i==SIDES/4-1 && j>=1 { // Dark click split; narrower geometry follows below.
                    let (r,g,b)=shape.shell();(r.saturating_sub(8),g.saturating_sub(8),b.saturating_sub(8))
                } else {shape.shell()}
            } else if shape==Shape::Gaming && j>=5 && (i==SIDES/2 || i==SIDES-1) {
                shape.accent()
            } else {(47,56,76)};
            add([mesh[j][i],mesh[j][n],mesh[j+1][n],mesh[j+1][i]],color);
        }
    }
    for (j,is_front) in [(0,true),(LEN-1,false)] {
        let z=Z[j]; let mid=[stations[j].1,0.13,z];
        for i in 0..SIDES {
            let (a,b)=(mesh[j][i],mesh[j][(i+1)%SIDES]);
            let color=if i<SIDES/2 {shape.shell()}else{(47,56,76)};
            add(if is_front{[mid,b,a,a]}else{[mid,a,b,b]},color);
        }
    }
    // Longitudinal groove precisely tracks the middle of the sculpted roof.
    let half=std::f32::consts::FRAC_PI_2;
    for j in 1..5 {
        let groove=|j,v| {let mut p=ring(j,half+v); p[1]+=0.004; p};
        add([groove(j,-0.027),groove(j,0.027),groove(j+1,0.027),groove(j+1,-0.027)],(28,36,54));
    }
    // Real cylindrical scroll wheel, standing proud of the shell.
    let center=ring(3,half);
    let wc=[center[0],center[1]+0.008,center[2]+0.055];
    let wheel=|side:f32, i:usize| -> Point {
        let a=i as f32*TAU/12.0;
        [wc[0]+side*0.076, wc[1]+0.123*a.sin(), wc[2]+0.123*a.cos()]
    };
    for i in 0..12 {
        let mut p=[wheel(1.0,i),wheel(-1.0,i),wheel(-1.0,i+1),wheel(1.0,i+1)];
        p.reverse();
        add(p,if i%2==0 {(49,63,87)}else{(68,84,114)});
        for side in [-1.0,1.0] {
            let m=[wc[0]+side*0.076,wc[1],wc[2]];
            let a=wheel(side,i); let b=wheel(side,i+1);
            add(if side>0.0{[m,b,a,a]}else{[m,a,b,b]},shape.accent());
        }
    }
    faces.sort_unstable_by(|a,b|a.depth.total_cmp(&b.depth));
    for face in faces {paint(&face.poly.map(to_screen),face.color);}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(shape:Shape,angle:f32)->Vec<(Vec<(i32,i32)>,Color)> {
        let mut out=Vec::new();
        draw(shape,angle,(10,20,280,187),|p,c|out.push((p.to_vec(),c)));
        out
    }
    #[test]
    fn shapes_rotate_inside_their_card() {
        for shape in [Shape::Classic,Shape::Gaming,Shape::Ergonomic] {
            let a=frame(shape,0.3);
            assert_ne!(a,frame(shape,1.3));
            for i in 0..24 {
                let p=frame(shape,i as f32*TAU/24.0);
                assert!((35..155).contains(&p.len()));
                assert!(p.iter().flat_map(|(p,_)|p).all(|&(x,y)|(10..290).contains(&x)&&(20..207).contains(&y)));
            }
        }
    }
    #[test]
    fn variants_are_not_the_same_mesh() {
        assert_ne!(frame(Shape::Classic,0.5),frame(Shape::Gaming,0.5));
        assert_ne!(frame(Shape::Gaming,0.5),frame(Shape::Ergonomic,0.5));
    }
}
