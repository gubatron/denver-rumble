//! Reuse the shadow casters looking straight down. Only a change in scenery
//! invalidates the roof map. Both falling particles and settled snow read it.
use super::*;

const SIZE: i32 = 1536;
const UNIT: u32 = 9;
const OVERHEAD: [f32; 16] = [
    1. / 112.,
    0.,
    0.,
    0.,
    0.,
    0.,
    -1. / 32.,
    0.,
    0.,
    1. / 112.,
    0.,
    0.,
    0.,
    0.,
    0.875,
    1.,
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sky {
    Clear,
    Rain,
    Snow,
}
impl Sky {
    fn at(level: Level, wet: f32) -> Self {
        match level {
            Level::Underground | Level::Capitol => Self::Clear,
            // The museum plaza is wet from melting snow.
            Level::Tennyson | Level::ArtMuseum => Self::Snow,
            _ if wet > 0. => Self::Rain,
            _ => Self::Clear,
        }
    }
    fn count(self, full: bool, rich: bool) -> i32 {
        if self == Self::Clear {
            return 0;
        }
        let layers = if !full {
            1
        } else if rich {
            3
        } else {
            2
        };
        layers * if self == Self::Rain { 768 } else { 512 }
    }
}

pub(super) struct Weather {
    sky: Sky,
    pub(super) dirty: bool,
    frame: WebGlFramebuffer,
    roofs: WebGlTexture,
    program: Program,
}
impl Weather {
    pub(super) fn new(g: &Gl) -> Self {
        let roofs = texture(g, Gl::DEPTH_COMPONENT24, SIZE, SIZE, Gl::NEAREST);
        let frame = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
        attach(g, Gl::DEPTH_ATTACHMENT, &roofs);
        let common = shader!("common.glsl");
        Self {
            sky: Sky::Clear,
            dirty: true,
            frame,
            roofs,
            program: Program::new(
                g,
                "",
                &[common, shader!("weather.vert")],
                &[shader!("weather.frag")],
            ),
        }
    }
    pub(super) fn reset(&mut self, level: Level, wet: f32) {
        self.sky = Sky::at(level, wet);
        self.dirty = true;
    }
}
impl Gpu {
    pub(super) fn roofs(&mut self, v: &View) {
        if !v.cutaway || v.studio || self.weather.sky == Sky::Clear || !self.weather.dirty {
            return;
        }
        let g = &self.g;
        g.active_texture(Gl::TEXTURE0 + UNIT);
        g.bind_texture(Gl::TEXTURE_2D, None);
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.weather.frame));
        g.viewport(0, 0, SIZE, SIZE);
        g.clear(Gl::DEPTH_BUFFER_BIT);
        self.lit(&self.casters[0], v, &OVERHEAD);
        self.base.draw(g);
        self.lit(&self.casters[1], v, &OVERHEAD);
        self.props.draw(g, &self.cast);
        self.weather.dirty = false;
    }
    pub(super) fn winter(&self, p: &Program, scenery: bool) {
        self.g.uniform1i(
            p.at("snowCover"),
            (scenery && self.weather.sky == Sky::Snow) as i32,
        );
    }
    pub(super) fn weather_light(&self, p: &Program, v: &View) {
        self.g.uniform1i(p.at("roofMap"), UNIT as i32);
        let active = v.cutaway && !v.studio && self.weather.sky != Sky::Clear;
        self.g.uniform1f(
            p.at("weatherTime"),
            if active { v.tick / HZ as f32 } else { -1. },
        );
    }
    pub(super) fn bind_roofs(&self) {
        self.g.active_texture(Gl::TEXTURE0 + UNIT);
        self.g
            .bind_texture(Gl::TEXTURE_2D, Some(&self.weather.roofs));
    }
    pub(super) fn precipitate(&self, v: &View, s: &Screen, sun: &[f32; 16]) {
        let count = self.weather.sky.count(self.full, self.rich);
        if count == 0 || !v.cutaway || v.studio {
            return;
        }
        let g = &self.g;
        let p = &self.weather.program;
        self.lit(p, v, sun);
        self.image(p, 1, "depth", &s.depth);
        self.image(p, 8, "mask", &s.mask.image);
        g.uniform1i(p.at("snowing"), (self.weather.sky == Sky::Snow) as i32);
        g.uniform1f(p.at("pixelSize"), v.span.1 / s.size.1 as f32);
        g.bind_vertex_array(Some(&self.empty));
        g.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outdoor_budgets() {
        for level in Level::CAMPAIGN_ONLY {
            assert_eq!(Sky::at(level, 1.), Sky::Clear);
        }
        for level in Level::ALL {
            let wet = Env::of(level).wet;
            let sky = Sky::at(level, wet);
            assert_eq!(sky == Sky::Rain, wet > 0. && level != Level::ArtMuseum);
            assert_eq!(
                sky == Sky::Snow,
                matches!(level, Level::Tennyson | Level::ArtMuseum)
            );
            let counts = [
                sky.count(false, true),
                sky.count(true, false),
                sky.count(true, true),
            ];
            if sky == Sky::Clear {
                assert_eq!(counts, [0; 3]);
            } else {
                assert!(
                    counts[0] > 0
                        && counts[0] < counts[1]
                        && counts[1] < counts[2]
                        && counts[2] <= 2304
                );
            }
        }
    }
    #[test]
    fn overhead_depth_keeps_the_roof_and_excludes_everything_below() {
        let depth = |y: f32| (y * OVERHEAD[6] + OVERHEAD[14]) * 0.5 + 0.5;
        for top in [0., 1.6, 4., 16., 48.] {
            let nearest = depth(top).min(depth(0.));
            let roof = 60. - 64. * nearest;
            assert!(nearest.is_finite() && (0. ..1.).contains(&nearest));
            assert!((roof - top).abs() < 0.001);
            assert!(top - 0.2 < roof - 0.08 && top + 0.1 > roof);
        }
    }
}
