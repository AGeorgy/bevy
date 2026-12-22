//! Keep each editable source at its authored index. Selecting a source does
//! not reorder lights or change the shared blending and occlusion settings.
use super::*;

#[derive(Default)]
pub(super) struct Sources {
    disks: List<10>,
    ambient: List<5>,
    blockers: List<3>,
}
#[derive(Default)]
struct List<const N: usize> {
    saved: Vec<[f32; N]>,
    current: usize,
}
impl<const N: usize> List<N> {
    fn edit(&mut self, active: [f32; N], key: KeyCode) -> [f32; N] {
        if self.saved.is_empty() {
            self.saved.push(active);
        }
        self.saved[self.current] = active;
        match key {
            KeyCode::Equal => {
                self.saved.insert(self.current, active);
            }
            KeyCode::Minus if self.saved.len() > 1 => {
                self.saved.remove(self.current);
                self.current = self.current.min(self.saved.len() - 1);
            }
            KeyCode::PageUp => self.current = (self.current + 1) % self.saved.len(),
            KeyCode::PageDown => {
                self.current = (self.current + self.saved.len() - 1) % self.saved.len()
            }
            _ => {}
        }
        self.saved[self.current]
    }
    fn rows(&self, active: [f32; N]) -> impl Iterator<Item = [f32; N]> + '_ {
        (0..self.saved.len().max(1)).map(move |i| {
            if i == self.current {
                active
            } else {
                self.saved[i]
            }
        })
    }
}
impl Draft {
    fn disk(&self) -> [f32; 10] {
        let v = &self.pages[10];
        let c = &self.pages[11];
        [
            v[1],
            v[2],
            v[3],
            v[4],
            v[5],
            v[6],
            c[0],
            c[1],
            c[2],
            self.pages[18][6],
        ]
    }
    fn ambient(&self) -> [f32; 5] {
        let v = &self.pages[18];
        [self.pages[10][0], v[2], v[3], v[4], v[5]]
    }
    fn blocker(&self) -> [f32; 3] {
        self.pages[11][3..6].try_into().unwrap()
    }

    pub(super) fn select_source(&mut self, page: usize, key: KeyCode) {
        match page {
            10 => {
                let v = self.sources.disks.edit(self.disk(), key);
                self.pages[10][1..7].copy_from_slice(&v[..6]);
                self.pages[11][..3].copy_from_slice(&v[6..9]);
                self.pages[18][6] = v[9];
            }
            11 => {
                let v = self.sources.blockers.edit(self.blocker(), key);
                self.pages[11][3..6].copy_from_slice(&v);
            }
            18 => {
                let v = self.sources.ambient.edit(self.ambient(), key);
                self.pages[10][0] = v[0];
                self.pages[18][2..6].copy_from_slice(&v[1..]);
            }
            _ => return,
        }
        self.edited[page] = true;
    }

    pub(super) fn emitters(
        &self,
        delta: Vec2,
    ) -> Result<(Vec<SdfLight>, Vec<Blocker>), &'static str> {
        let mut lights = Vec::new();
        for row in self.sources.ambient.rows(self.ambient()) {
            lights.push(SdfLight::ambient(color(&row[1..])?, row[0])?);
        }
        for row in self.sources.disks.rows(self.disk()) {
            let falloff = [Falloff::Linear, Falloff::Squared, Falloff::Inverse][choice(row[5], 2)?];
            let center = Vec2::new(row[1], row[2]) + delta;
            lights.push(SdfLight::disk(
                color(&row[6..])?,
                row[0],
                center.into(),
                row[3],
                row[4],
                falloff,
            )?);
        }
        let blockers = self
            .sources
            .blockers
            .rows(self.blocker())
            .map(|[x, y, r]| Blocker::disk([x, y], r))
            .collect::<Result<_, _>>()?;
        Ok((lights, blockers))
    }
}
