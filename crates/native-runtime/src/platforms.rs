//! Moving native platforms and riders.
use crate::actor::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformMotion {
    Horizontal,
    Vertical,
    Seesaw,
    Falling,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Platform {
    pub position: Vec3,
    pub velocity: Vec3,
    pub motion: PlatformMotion,
    pub bounds: Vec3,
    pub riders: Vec<u64>,
    pub falling: bool,
}
impl Platform {
    pub fn tick(&mut self, dt: f32) -> Vec3 {
        let before = self.position;
        if self.motion == PlatformMotion::Falling || self.falling {
            self.velocity.y -= 0.25 * dt;
            self.falling = true;
        }
        self.position.x += self.velocity.x * dt;
        self.position.y += self.velocity.y * dt;
        Vec3 {
            x: self.position.x - before.x,
            y: self.position.y - before.y,
            z: self.position.z - before.z,
        }
    }
    pub fn carry(&self, rider: &mut Vec3, delta: Vec3) {
        *rider = rider.translated(delta);
    }
    pub fn seesaw(&mut self, weight: f32) {
        if self.motion == PlatformMotion::Seesaw {
            self.velocity.x = weight.clamp(-1., 1.);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn platform_delta_carries_rider() {
        let mut p = Platform {
            position: Vec3::ZERO,
            velocity: Vec3 {
                x: 2.,
                y: 0.,
                z: 0.,
            },
            motion: PlatformMotion::Horizontal,
            bounds: Vec3::ZERO,
            riders: vec![1],
            falling: false,
        };
        let d = p.tick(0.5);
        let mut r = Vec3::ZERO;
        p.carry(&mut r, d);
        assert_eq!(r.x, 1.);
    }
    #[test]
    fn falling_platform_accelerates() {
        let mut p = Platform {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            motion: PlatformMotion::Falling,
            bounds: Vec3::ZERO,
            riders: vec![],
            falling: false,
        };
        p.tick(1.);
        assert!(p.velocity.y < 0.);
    }
    #[test]
    fn seesaw_clamps_weight() {
        let mut p = Platform {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            motion: PlatformMotion::Seesaw,
            bounds: Vec3::ZERO,
            riders: vec![],
            falling: false,
        };
        p.seesaw(4.);
        assert_eq!(p.velocity.x, 1.);
    }
}
