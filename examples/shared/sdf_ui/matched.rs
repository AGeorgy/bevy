//! Renderer-independent descriptions shared with the clean stock adapter.
pub const COLORS: [[f32; 3]; 3] = [[0.85, 0.15, 0.1], [0.1, 0.55, 0.95], [0.2, 0.8, 0.4]];
#[derive(Clone, Debug, PartialEq)]
pub struct Stimulus {
    pub case: u8,
    pub palette: [[f32; 3]; 3],
    pub size: [u32; 2],
    pub frame: u32,
    pub backend: &'static str,
    pub format: &'static str,
    pub items: Vec<RectItem>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RectItem {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 3],
    pub radius: f32,
    pub border: f32,
    pub angle: f32,
    pub scale: f32,
    pub delta: [f32; 2],
    pub clips: Vec<[f32; 2]>,
    pub ramp: u8,
    pub radial_radius: f32,
    pub shadow: bool,
}
pub fn stimulus(case: u8, size: [u32; 2], frame: u32) -> Result<Stimulus, &'static str> {
    if !(1..=10).contains(&case) || size[0].min(size[1]) <= 160 {
        return Err("Invalid matched scene");
    }
    let [w, h] = size.map(|n| n as f32);
    let cell = [w / 13., h / 12.];
    let d = 0.7 * cell[0].min(cell[1]);
    let angle = core::f32::consts::TAU * ((frame % 600) as f32 / 600.);
    let wave = super::sin(angle);
    let mut items = Vec::with_capacity(130);
    for i in 0..130 {
        let center = [
            ((i % 13) as f32 + 0.5) * cell[0],
            ((i / 13) as f32 + 0.5) * cell[1],
        ];
        let side = d.round();
        let size = [
            side,
            if matches!(case, 3 | 4) {
                side
            } else {
                (d * 0.75).round()
            },
        ];
        // Snap the authored origin. Rounding just the center leaves an
        // odd-sized rectangle straddling a pixel boundary on one side.
        let center = core::array::from_fn(|axis| {
            let half = 0.5 * size[axis];
            (center[axis] - half).round() + half
        });
        let mut item = RectItem {
            center,
            size,
            color: COLORS[i % 3],
            radius: 0.,
            border: 0.,
            angle: 0.,
            scale: 1.,
            delta: [0.; 2],
            clips: vec![],
            ramp: 0,
            radial_radius: 0.,
            shadow: false,
        };
        if matches!(case, 2 | 8..=10) {
            item.radius = 0.15 * d;
        }
        match case {
            3 => item.radius = 0.5 * side,
            4 => item.border = 2.,
            5..=7 => {
                item.ramp = case - 4;
                if case == 6 {
                    item.radial_radius = 0.375 * d;
                }
            }
            8 => item.shadow = true,
            9 => {
                item.angle = angle;
                item.delta = [4. * wave, 3. * wave];
                item.scale = 1. + 0.1 * wave;
            }
            10 => {
                item.clips = vec![[side; 2], [(0.7 * d).round(), (0.6 * d).round()]];
                item.delta[0] = 0.25 * d * wave;
            }
            _ => {}
        }
        items.push(item);
    }
    Ok(Stimulus {
        palette: COLORS,
        case,
        size,
        frame,
        backend: "metal",
        format: "rgba8unorm",
        items,
    })
}

impl Stimulus {
    /// Isolate the pre-opacity shape mask. Keep gradient nodes, borders,
    /// transforms and the clip hierarchy on their original drawing paths.
    pub fn coverage_only(&mut self) {
        self.palette = [[1.; 3]; 3];
        for item in &mut self.items {
            item.color = [1.; 3];
            item.shadow = false;
        }
    }
}
