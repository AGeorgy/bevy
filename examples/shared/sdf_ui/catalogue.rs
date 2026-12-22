//! One source for reset geometry, editable fields and the verification fixtures.
use super::{CornerProfile, PolygonRadius, Shape};
use core::f32::consts::{PI, TAU};

pub const COUNT: usize = 44;
pub const EXTRA: usize = 8;
type Build = Result<Shape, &'static str>;

pub struct Field {
    initial: f32,
    pub step: f32,
}
pub struct Row {
    pub fields: &'static [Field],
    construct: fn(&[f32]) -> Build,
}
impl Row {
    pub fn values(&self) -> Vec<f32> {
        self.fields.iter().map(|f| f.initial).collect()
    }
    pub fn build(&self, values: &[f32]) -> Build {
        if values.iter().any(|v| !v.is_finite()) {
            return Err("Expected finite parameters");
        }
        (self.construct)(values)
    }
    pub fn edit(&self, values: &mut [f32], index: usize, value: f32) -> Build {
        let mut candidate = values.to_vec();
        *candidate.get_mut(index).ok_or("Unknown field")? = value;
        let shape = self.build(&candidate)?;
        values[index] = value;
        Ok(shape)
    }
}

fn count(value: f32) -> Result<u32, &'static str> {
    // Bound interactive allocation only. The geometry API has no editor limit.
    if value.fract() != 0. || !(1.0..=4096.0).contains(&value) {
        return Err("Expected a whole count in the editing range");
    }
    Ok(value as u32)
}

macro_rules! row {
    ($($name:ident = $value:expr $(=> $step:expr)?),+ ; $shape:expr) => {
        Row {
            fields:&[$(Field{initial:$value,step:row!(@step $($step)?)}),+],
            construct: |values| {
                let &[$($name),+] = values else {return Err("Wrong parameter count");};
                $shape
            }
        }
    };
    (@step) => {1.0};
    (@step $x:expr) => {$x};
}

pub fn row(id: usize) -> Result<Row, &'static str> {
    Ok(match id {
        1 => row!(r=50.; Shape::circle(r)),
        2 => row!(w=120.,h=80.,a=8.,b=16.,c=24.,d=32.,profile=0.,diagonal=0.=>0.25; {
            let style=match profile {0.=>CornerProfile::Circular,1.=>CornerProfile::Parabolic,2.=>CornerProfile::Cosine,3.=>CornerProfile::Cubic,_=>return Err("Unknown profile")};
            let radii=if diagonal==0.{[a,b,c,d]}else{[style.setback(diagonal.try_into()?)?.get();4]};
            Shape::profiled_box(w,h,radii,style)
        }),
        3 => row!(w=120.,h=80.,cut=12.; Shape::chamfer_box(w,h,cut)),
        4 => row!(w=120.,h=80.; Shape::rectangle(w,h)),
        5 => row!(x=-40.,y=0.,u=40.,v=0.,w=20.; Shape::oriented_box([x,y],[u,v],w)),
        6 => row!(x=-40.,y=0.,u=40.,v=0.,r=0.; Shape::segment([x,y],[u,v],r)),
        7 => row!(w=100.,h=60.; Shape::rhombus(w,h)),
        8 => row!(a=60.,b=100.,h=70.; Shape::trapezoid(a,b,h)),
        9 => row!(w=90.,h=60.,offset=20.; Shape::parallelogram(w,h,offset)),
        10 => row!(side=90.; Shape::equilateral(side)),
        11 => row!(w=80.,h=100.; Shape::isosceles(w,h)),
        12 => row!(x=-40.,y=30.,u=10.,v=-45.,a=50.,b=20.; Shape::triangle([[x,y],[u,v],[a,b]])),
        13 => row!(x=-40.,y=0.,u=40.,v=0.,a=20.,b=10.; Shape::uneven_capsule([x,y],[u,v],a,b)),
        14 => row!(r=50.; Shape::regular_polygon(5,PolygonRadius::Circumradius(r.try_into()?))),
        15 => row!(r=50.,apothem=0.; Shape::regular_polygon(6,match apothem {
            0.=>PolygonRadius::Circumradius(r.try_into()?),1.=>PolygonRadius::Apothem(r.try_into()?),_=>return Err("Unknown radius mode")
        })),
        16 => row!(r=50.; Shape::regular_polygon(8,PolygonRadius::Circumradius(r.try_into()?))),
        17 => row!(r=50.; Shape::star(6,r,r*0.57735026)),
        18 => row!(r=50.; Shape::star(5,r,r*0.381966)),
        19 => row!(tips=5.,r=50.,inner=25.; Shape::star(count(tips)?,r,inner)),
        20 => row!(r=50.,start=0.=>0.05,sweep=PI*0.5=>0.05; Shape::pie(r,start,sweep)),
        21 => row!(r=50.,y=10.; Shape::cut_disk(r,y)),
        22 => row!(r=45.,w=10.,start=0.=>0.05,sweep=PI=>0.05; Shape::arc(r,w,start,sweep)),
        23 => row!(r=50.,w=10.,start=0.=>0.05,sweep=TAU=>0.05; Shape::ring(r,w,start,sweep)),
        24 => row!(r=36.,sweep=PI=>0.05,leg=25.,w=10.; Shape::horseshoe(r,sweep,leg,w)),
        25 => row!(w=100.,h=60.; Shape::vesica(w,h)),
        26 => row!(x=-40.,y=0.,u=40.,v=0.,w=40.; Shape::oriented_vesica([x,y],[u,v],w)),
        27 => row!(r=50.,cut=45.,x=24.,y=0.; Shape::moon(r,cut,[x,y])),
        28 => row!(r=50.,h=0.6=>0.01; Shape::circle_cross(r,h)),
        29 => row!(span=60.,a=16.,b=30.,bulge=0.8=>0.01; Shape::egg(span,a,b,bulge)),
        30 => row!(size=80.; Shape::heart(size)),
        31 => row!(span=100.,w=28.,inset=0.; Shape::cross(span,w,inset)),
        32 => row!(side=60.,r=10.; Shape::rounded_x(side,r)),
        33 => {
            row!(a=-40.,b=-30.,c=40.,d=-30.,e=10.,f=0.,g=40.,h=30.,i=-40.,j=30.; Shape::polygon(&[[a,b],[c,d],[e,f],[g,h],[i,j]]))
        }
        34 => row!(a=50.,b=30.; Shape::ellipse(a,b)),
        35 => row!(c=0.02=>0.001; Shape::parabola(c)),
        36 => row!(w=100.,h=40.; Shape::parabola_segment(w,h)),
        37 => row!(x=-40.,y=0.,u=0.,v=-60.,a=40.,b=0.,r=0.; Shape::quadratic([x,y],[u,v],[a,b],r)),
        38 => row!(r=50.,h=0.5=>0.01; Shape::blobby_cross(r,h)),
        39 => row!(w=80.,h=40.; Shape::tunnel(w,h)),
        40 => row!(steps=5.,run=16.,rise=12.; Shape::stairs(count(steps)?,run,rise)),
        41 => row!(r=50.; Shape::quadratic_circle(r)),
        42 => row!(r=50.,product=0.25=>0.01,extent=1.=>0.05; Shape::hyperbola(r,product,extent)),
        43 => row!(size=100.; Shape::cool_s(size)),
        44 => row!(r=22.,angle=PI/3.=>0.05; Shape::circle_wave(r,angle)),
        45 => row!(x=-40.,y=0.,u=40.,v=0.,r=12.; Shape::capsule([x,y],[u,v],r)),
        46 => {
            row!(x=-40.,y=0.,u=40.,v=0.,dash=12.,gap=6.,phase=0.,r=0.; Shape::dashed([x,y],[u,v],dash,gap,phase,r))
        }
        47 => {
            row!(a=-60.,b=-40.,c=60.,d=-40.,e=60.,f=40.,g=-60.,h=40.; Shape::quad([[a,b],[c,d],[e,f],[g,h]]))
        }
        48 => {
            row!(a=-40.,b=0.,c=0.,d=-40.,e=40.,f=0.,r=0.; Shape::polyline(&[[a,b],[c,d],[e,f]],r))
        }
        49 => row!(x=0.,y=0.,angle=0.=>0.05; Shape::half_plane([x,y],angle)),
        50 => row!(x=0.,y=0.,angle=0.=>0.05; Shape::corner([x,y],angle)),
        51 => row!(r=50.,w=10.,start=0.=>0.05,sweep=PI=>0.05; Shape::ring(r,w,start,sweep)),
        52 => {
            row!(a=-40.,b=0.,c=-20.,d=-60.,e=20.,f=60.,g=40.,h=0.; Shape::cubic([[a,b],[c,d],[e,f],[g,h]],0.05))
        }
        _ => return Err("Unknown shape"),
    })
}
pub fn example(id: usize) -> Build {
    let entry = row(id)?;
    entry.build(&entry.values())
}

/// Low and high examples with the other settings held fixed. Unbounded
/// dimensions use representative values, never clamps on ordinary edits.
pub fn endpoints(id: usize, i: usize, v: &[f32]) -> [f32; 2] {
    match (id, i) {
        (2, 0) => [(v[2] + v[3]).max(v[4] + v[5]), v[0].max(180.)],
        (2, 1) => [(v[2] + v[5]).max(v[3] + v[4]), v[1].max(180.)],
        (2, 2..=5) => {
            let j = i - 2;
            let next = v[2 + (j + 1) % 4];
            let prev = v[2 + (j + 3) % 4];
            [0., (v[j % 2] - next).min(v[1 - j % 2] - prev)]
        }
        (2, 6) => [0., 3.],
        (2, 7) => {
            let factor = [
                core::f32::consts::SQRT_2 - 1.,
                0.5,
                core::f32::consts::FRAC_2_PI,
                2. / 3.,
            ][v[6] as usize];
            let half = 0.5 * v[0].min(v[1]);
            let high = half * factor;
            // Undo only an outward rounding at the coupled setback limit.
            [
                0.,
                if high / factor > half {
                    high.next_down()
                } else {
                    high
                },
            ]
        }
        (3, 0 | 1) => [2. * v[2], v[i].max(180.)],
        (3, 2) => [0., 0.5 * v[0].min(v[1])],
        (48, j) if j + 1 == v.len() => [0., 120.],
        (5 | 6 | 13 | 26 | 45 | 46, 0..=3)
        | (12 | 33 | 47 | 49 | 50 | 52, _)
        | (9, 2)
        | (27, 2 | 3)
        | (37, 0..=5)
        | (48, _)
        | (46, 6) => [-100., 100.],
        (15, 1) => [0., 1.],
        (19, 0) => [3., 32.],
        (19, 1) => [v[2], v[2].max(120.)],
        (19, 2) => [0., v[1]],
        (20, 1) | (22 | 23 | 51, 2) => [-PI, PI],
        (20, 2) | (22 | 23 | 51, 3) => [0., TAU],
        (21, 0) => [v[1].abs(), v[1].abs().max(120.)],
        (21, 1) => [-v[0], v[0]],
        (23 | 25 | 31 | 51, 0) => [v[1], v[1].max(120.)],
        (23 | 51 | 25, 1) => [0., v[0]],
        (24, 1) => [0.01, TAU],
        (26, 4) => [0., super::Vec2::new(v[2] - v[0], v[3] - v[1]).length()],
        (28 | 38 | 42, 1) | (29, 3) => [0.01, 1.],
        (29, 0) => [(v[1] - v[2]).abs() + 0.01, v[0].max(120.)],
        (29, 1 | 2) => [(v[3 - i] - v[0] + 0.01).max(0.), v[3 - i] + v[0] - 0.01],
        (31, 1) => [2. * v[2], v[0]],
        (31, 2) => [0., 0.5 * v[1]],
        (35, 0) => [-0.1, 0.1],
        (40, 0) => [1., 16.],
        (42, 0) | (44, 0) | (46, 4) => [0.01, 100.],
        (44, 1) => [0.01, PI * 0.5],
        _ => [0., 120.],
    }
}
