//! Pointer positions in the visible game picture, measured from its top left.

use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IrPointer([f32; 2]);

impl IrPointer {
    pub fn new(x: f32, y: f32) -> Option<Self> {
        ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some(Self([x, y]))
    }

    /// Map window pixels into the centered picture. The bars contain no IR pointer.
    pub fn from_window(x: f64, y: f64, width: u32, height: u32, aspect: f64) -> Option<Self> {
        let (width, height) = (f64::from(width), f64::from(height));
        let picture_height = height.min(width / aspect);
        let picture_width = picture_height * aspect;
        Self::new(
            ((x - (width - picture_width) / 2.0) / picture_width) as f32,
            ((y - (height - picture_height) / 2.0) / picture_height) as f32,
        )
    }

    /// Two sensor-bar lights in camera coordinates. The projection accounts
    /// for the guest's screen axes and its default below-screen sensor bar.
    pub fn lights(self) -> [[u16; 2]; 2] {
        let [x, y] = self.0;
        let x = (511.5 + (0.5 - x) * 450.0).round() as u16;
        let y = (281.0 + (y - 0.5) * 450.0).round() as u16;
        [[x - 80, y], [x + 80, y]]
    }

    /// Move proportionally to stick deflection and time since the last poll.
    pub(crate) fn moved(current: Option<Self>, axes: [f32; 2], elapsed: Duration) -> Option<Self> {
        const DEADZONE: f32 = 0.20;
        let axes = axes.map(|v| v.signum() * ((v.abs() - DEADZONE) / (1.0 - DEADZONE)).max(0.0));
        if axes == [0.0; 2] {
            return None;
        }
        let [x, y] = current.unwrap_or(Self([0.5, 0.5])).0;
        let step = elapsed.as_secs_f32().min(0.05);
        Some(Self([
            (x + axes[0] * step).clamp(0.0, 1.0),
            (y - axes[1] * step).clamp(0.0, 1.0),
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_maps_the_picture_and_hides_in_the_bars() {
        assert_eq!(
            IrPointer::from_window(800.0, 450.0, 1600, 900, 4.0 / 3.0),
            IrPointer::new(0.5, 0.5)
        );
        assert_eq!(
            IrPointer::from_window(199.0, 450.0, 1600, 900, 4.0 / 3.0),
            None
        );
        assert_eq!(IrPointer::from_window(0.0, 0.0, 0, 0, 4.0 / 3.0), None);
        assert_eq!(IrPointer::new(f32::NAN, 0.5), None);
    }

    #[test]
    fn stick_ignores_drift_then_moves_and_clamps() {
        let tick = Duration::from_millis(50);
        assert_eq!(IrPointer::moved(None, [0.1, -0.2], tick), None);
        assert_eq!(
            IrPointer::moved(None, [1.0, 1.0], tick),
            IrPointer::new(0.55, 0.45)
        );
        assert_eq!(
            IrPointer::moved(IrPointer::new(0.99, 0.01), [1.0, 1.0], tick),
            IrPointer::new(1.0, 0.0)
        );
        assert_eq!(
            IrPointer::moved(None, [1.0, 1.0], Duration::from_secs(5)),
            IrPointer::new(0.55, 0.45)
        );
    }

    #[test]
    fn lights_map_the_screen_axes_and_stay_inside_the_camera() {
        assert_eq!(
            IrPointer::new(0.5, 0.5).unwrap().lights(),
            [[432, 281], [592, 281]]
        );
        assert_eq!(
            IrPointer::new(0.0, 0.0).unwrap().lights(),
            [[657, 56], [817, 56]]
        );
        assert_eq!(
            IrPointer::new(1.0, 1.0).unwrap().lights(),
            [[207, 506], [367, 506]]
        );
    }
}
