//! Translate validated control values into Bevy components.
use super::*;

impl Draft {
    pub(super) fn stroke(&self) -> Result<SdfStroke, &'static str> {
        let v = &self.pages[3];
        Ok(SdfStroke {
            paint: color(&self.pages[2][4..])?,
            width: if choice(v[2], 1)? == 1 {
                StrokeWidth::Fixed(v[0].try_into()?)
            } else {
                StrokeWidth::Scaled(v[0].try_into()?)
            },
            alignment: [
                StrokeAlignment::Inner,
                StrokeAlignment::Center,
                StrokeAlignment::Outer,
            ][choice(v[1], 2)?],
        })
    }
    pub(super) fn gradient(&self) -> Result<SdfGradients, &'static str> {
        let v = &self.pages[4];
        let center = [v[2], v[3]];
        let extent = [
            Extent::ClosestCorner,
            Extent::FarthestCorner,
            Extent::ClosestSide,
            Extent::FarthestSide,
            Extent::Ellipse([v[5]; 2]),
            Extent::Ellipse([v[5], v[6]]),
        ][choice(v[4], 5)?];
        let stroke = choice(v[8], 1)? == 1;
        let mut gradients = SdfGradients::default();
        if stroke {
            gradients.fill = self.other_ramp.clone();
        } else {
            gradients.stroke = self.other_ramp.clone();
        }
        let mut stops = Vec::new();
        for (i, saved) in self.stops.iter().enumerate() {
            let stop = if i == self.stop {
                &self.pages[5]
            } else {
                saved
            };
            stops.push(Stop {
                color: color(stop)?,
                position: match choice(stop[5], 2)? {
                    0 => StopPosition::Auto,
                    1 => StopPosition::Fraction(stop[4]),
                    _ => StopPosition::Absolute(stop[4]),
                },
                hint: stop[6].try_into()?,
            });
        }
        let space = choice(v[7], 10)?;
        let ramp = match choice(v[0], 5)? {
            0 => return Ok(gradients),
            1 => Ramp::Linear(v[1]),
            2 => Ramp::Radial { center, extent },
            3 => Ramp::Conic {
                center,
                start: v[1],
            },
            4 => Ramp::Distance(self.pages[6][0], self.pages[6][0] + v[9]),
            _ => Ramp::Direction,
        };
        let mut g = SdfGradient::new(ramp, stops)?;
        g.space = [
            Space::LinearRgba,
            Space::Srgba,
            Space::Oklaba,
            Space::Oklcha,
            Space::OklchaLong,
            Space::Hsla,
            Space::HslaLong,
            Space::Hsva,
            Space::HsvaLong,
            Space::Okhsla,
            Space::OkhslaLong,
        ][space];
        if stroke {
            gradients.stroke = Some(g);
        } else {
            gradients.fill = Some(g);
        }
        Ok(gradients)
    }

    // A first switch copies the current ramp as a starting point. Later
    // switches restore the other coat's own controls and selected stop.
    pub(super) fn swap_coats(&mut self) {
        let gradients = self.gradient().unwrap();
        let current = self.pages[4][8];
        self.other_ramp = if current == 0. {
            gradients.fill
        } else {
            gradients.stroke
        };
        let saved = RampControls {
            pages: self.pages[4..=6].to_vec(),
            stops: self.stops.clone(),
            selected: self.stop,
        };
        if let Some(other) = self.other_controls.replace(saved) {
            self.pages[4..=6].clone_from_slice(&other.pages);
            self.stops = other.stops;
            self.stop = other.selected;
        }
        self.pages[4][8] = 1. - current;
        self.edited[4] = true;
    }

    pub(super) fn select_stop(&mut self, keys: &ButtonInput<KeyCode>) {
        self.stops[self.stop].clone_from(&self.pages[5]);
        if keys.just_pressed(KeyCode::Insert) || keys.just_pressed(KeyCode::Equal) {
            self.stop += 1;
            self.stops.insert(self.stop, self.pages[5].clone());
        } else if (keys.just_pressed(KeyCode::Delete) || keys.just_pressed(KeyCode::Minus))
            && self.stops.len() > 1
        {
            self.stops.remove(self.stop);
            self.stop = self.stop.min(self.stops.len() - 1);
        } else if keys.just_pressed(KeyCode::PageUp) {
            self.stop = (self.stop + 1) % self.stops.len();
        } else if keys.just_pressed(KeyCode::PageDown) {
            self.stop = (self.stop + self.stops.len() - 1) % self.stops.len();
        } else {
            return;
        }
        self.pages[5].clone_from(&self.stops[self.stop]);
        self.edited[5] = true;
    }
    pub(super) fn modifiers(&self) -> Result<(SdfModifiers, Option<SdfCopies>), &'static str> {
        let v = &self.pages[7];
        let mut ops = Vec::new();
        let range = [
            Some(Modifier::offset(v[0])?),
            (v[1] != 0.).then(|| Modifier::shell(v[1])).transpose()?,
            (v[3] != 0.)
                .then(|| Modifier::bands(v[2], v[3], v[4]))
                .transpose()?,
        ];
        for i in permutation::<3>(self.order[0]) {
            ops.extend(range[i]);
        }
        let v = &self.pages[8];
        let domain = [
            Modifier::wave(v[0], v[1], v[2])?,
            Modifier::bend(v[3])?,
            Modifier::twist(v[4])?,
            Modifier::rotate(v[5])?,
        ];
        ops.extend(permutation::<4>(self.order[1]).map(|i| domain[i]));
        let v = &self.pages[9];
        let pitch = [v[1], v[2]];
        let origin = [v[3], v[4]];
        let count = choice(v[5], 256)? as u32;
        let alternate = choice(v[7], 1)? == 1;
        let kind = choice(v[0], 12)?;
        let mut copies = None;
        let range = &self.pages[19];
        let index = |x: f32| choice(x + 16., 32).map(|i| i as i32 - 16);
        let (x0, x1, y0, y1) = (
            index(range[0])?,
            index(range[1])?,
            index(range[2])?,
            index(range[3])?,
        );
        if x1 < x0 || y1 < y0 {
            return Err("Reversed grid range");
        }
        let flip = choice(range[4], 1)? == 1;
        let cell = &self.pages[20];
        index(cell[0])?;
        index(cell[1])?;
        CopyTransform::new(
            [cell[2], cell[3]],
            cell[5],
            cell[4],
            choice(cell[6], 1)? == 1,
        )?;
        if pitch.iter().any(|&v| v <= 0.) || count == 0 {
            return Err("Expected positive spacing and count");
        }

        match kind {
            0 => {}
            1 => ops.push(Modifier::grid(pitch, origin)?),
            2 => ops.push(Modifier::mirrored_grid(pitch)?),
            3 => ops.push(Modifier::row(v[1], v[3], alternate)?),
            4 => ops.push(Modifier::mirror(v[6])?),
            5 => ops.push(Modifier::octants()),
            6 => ops.push(Modifier::polar(count, v[6])?),
            7 => {
                copies = Some(SdfCopies(Repetition::polar(
                    count, v[6], origin, alternate,
                )?))
            }
            10..=12 => {
                let shape = if matches!(self.model, 33 | 48) {
                    self.path(&self.geometry)?
                } else {
                    catalogue::row(self.model)?.build(&self.geometry)?
                };
                self.check_repeat_support(&shape)?;
                let domain = if kind == 12 {
                    Repetition::row(pitch[0], alternate, flip)?
                } else {
                    Repetition::infinite_grid(pitch, [kind == 11; 2])?
                };
                copies = Some(SdfCopies(domain.with_origin(origin)?));
            }
            _ => {
                let x = choice(v[8], 16)? as i32;
                let y = choice(v[9], 16)? as i32;
                let (xs, ys) = if self.edited[19] {
                    ([x0, x1], [y0, y1])
                } else {
                    ([-x, x], [-y, y])
                };
                copies = Some(SdfCopies(
                    Repetition::grid(pitch, xs, ys, kind == 9, [alternate, flip])?
                        .with_origin(origin)?,
                ));
            }
        }
        // Only edited keys need transforms. Keep cells from other domains in the
        // draft, so a change of layout or range can be undone without losing edits.
        if let Some(SdfCopies(domain)) = &mut copies {
            for (&(x, y), &[dx, dy, scale, angle, mirror]) in &self.cells {
                let Some(base) = domain.at([x, y]) else {
                    continue;
                };
                let transform = base.parameters().0.inverse();
                let axis = transform.matrix2.y_axis;
                let rotation = bevy::math::ops::atan2(-axis.x, axis.y);
                let reflected = (transform.matrix2.determinant() < 0.) ^ (mirror == 1.);
                let offset = transform.translation + Vec2::new(dx, dy);
                domain.replace(
                    [x, y],
                    CopyTransform::new(offset.into(), rotation + angle, scale, reflected)?,
                )?;
            }
        }
        Ok((SdfModifiers(ops), copies))
    }
    pub(super) fn lights(
        &self,
        seconds: f32,
    ) -> Result<(SdfLighting, SdfOcclusion, LightMode), &'static str> {
        let v = &self.pages[10];
        let u = &self.pages[11];
        let controls = &self.pages[18];
        let motion = &self.pages[21];
        let active = choice(motion[0], 1)? == 1;
        if motion[1] <= 0. {
            return Err("Expected a positive period");
        }
        let phase = if active {
            bevy::math::ops::sin(seconds * core::f32::consts::TAU / motion[1] + motion[2])
        } else {
            0.
        };
        let (lights, blockers) = self.emitters(Vec2::new(motion[3], motion[4]) * phase)?;
        let size = core::num::NonZeroU32::new(choice(controls[1], 256)? as u32)
            .ok_or("Expected a group size")?;
        let mode = [
            LightMode::Direct,
            LightMode::Accumulated,
            LightMode::Grouped(size),
        ][choice(controls[0], 2)?];
        Ok((
            SdfLighting {
                lights,
                blend: [LightBlend::Add, LightBlend::Maximum][choice(v[7], 1)?],
            },
            SdfOcclusion {
                blockers,
                softness: u[6].try_into()?,
                ambient_radius: u[7].try_into()?,
                strength: u[8].try_into()?,
            },
            mode,
        ))
    }
    pub(super) fn effects(&self) -> Result<SdfEffects, &'static str> {
        let mut fx = SdfEffects::default();
        let rgb = &self.pages[17];
        let tint = |i: usize, alpha| color(&[rgb[i], rgb[i + 1], rgb[i + 2], alpha]);
        if self.edited[12] || self.edited[16] || self.edited[17] {
            let v = &self.pages[12];
            let halo = |i: usize| -> Result<Halo, &'static str> {
                Ok(Halo {
                    color: color(&self.pages[16][2 * i..])?,
                    radius: v[i].try_into()?,
                    intensity: v[i + 1].try_into()?,
                })
            };
            fx.glow = Some(halo(0)?);
            fx.bloom = Some(halo(2)?);
            fx.blur = v[4].try_into()?;
            fx.shadow = Some(Shadow::new([v[5], v[6]], tint(0, v[8])?, v[7].try_into()?)?);
        }
        if self.edited[13] {
            let v = &self.pages[13];
            fx.lens = Some(Lens::new(
                [v[0], v[1]],
                v[2],
                v[3].try_into()?,
                v[4].try_into()?,
            )?);
        }
        if self.edited[14] || self.edited[17] {
            let v = &self.pages[14];
            fx.grid = Some(bevy::sdf_ui::Grid::new(
                [v[0], v[1]],
                [v[2], v[3]],
                v[4],
                tint(3, v[5])?,
            )?);
            fx.fog = Some(Fog::new(
                [v[6], v[7]],
                v[8],
                tint(6, v[9])?,
                [Falloff::Linear, Falloff::Squared, Falloff::Inverse][choice(rgb[9], 2)?],
            )?);
        }
        Self::filter_effects(&mut fx, self.switches());
        Ok(fx)
    }
    pub(super) fn switches(&self) -> [bool; 10] {
        core::array::from_fn(|i| self.pages[23][i] == 1.)
    }
    pub(super) fn filter_effects(fx: &mut SdfEffects, enabled: [bool; 10]) {
        if !enabled[0] {
            fx.glow = None;
        }
        if !enabled[1] {
            fx.bloom = None;
        }
        if !enabled[2] {
            fx.blur = default();
        }
        if !enabled[3] {
            fx.shadow = None;
        }
        if !enabled[4] {
            fx.lens = None;
        }
        if !enabled[5] {
            fx.grid = None;
        }
        if !enabled[6] {
            fx.fog = None;
        }
    }
    pub(super) fn mask(&self) -> Result<SdfMask, &'static str> {
        let v = &self.pages[15];
        let pixel = &self.pages[22];
        let width = choice(pixel[0], 64)?;
        let height = choice(pixel[1], 64)?;
        if width == 0 || height == 0 {
            return Err("Expected positive mask size");
        }
        let x = choice(pixel[2], width - 1)?;
        let y = choice(pixel[3], height - 1)?;
        let mut texels = vec![SdfFill::default(); width * height];
        texels[0] = color(&v[4..])?;
        for (&(col, row), &paint) in &self.texels {
            if col < width && row < height {
                texels[row * width + col] = paint;
            }
        }
        if self.edited[22] {
            texels[y * width + x] = color(&pixel[4..])?;
        }
        let mut mask = SdfMask::new([width as u32, height as u32], texels)?;
        mask.set_displacement([v[0], v[1], v[2]])?;
        mask.strength = v[3].try_into()?;
        Ok(mask)
    }
}

// Mixed-radix selection enumerates every ordering once, starting at identity.
pub(super) fn permutation<const N: usize>(mut index: usize) -> [usize; N] {
    let mut result = core::array::from_fn(|i| i);
    for i in 0..N {
        result.swap(i, i + index % (N - i));
        index /= N - i;
    }
    result
}
