//! Controllers through SDL 3, as WitherBlitz's NSMB-Wii-Recompilation reads
//! them: buttons, sticks and triggers, rumble, and the motion sensors of
//! the controllers that have them (DualShock 4, DualSense, Switch Pro,
//! Joy-Cons and the others SDL knows).
//!
//! One library reads the whole controller because SDL, to read a
//! PlayStation controller's sensors over Bluetooth, or any Switch
//! controller at all, switches it to a report format that Windows' own
//! game-controller view no longer understands.
//!
//! Controllers keep a player slot each, in the order they connect; a slot
//! whose controller went away is the next new controller's.
//! SDL's button and motion events are off. [`Pads::update`] polls states
//! and uses device-added events to refresh the connected list.

use std::ffi::{c_char, CStr};

use sdl3_sys::events::{SDL_EVENT_GAMEPAD_ADDED, SDL_FlushEvent, SDL_HasEvent, SDL_SetEventEnabled};
use sdl3_sys::gamepad::*;
use sdl3_sys::hints::{SDL_SetHint, SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS};
use sdl3_sys::init::{SDL_Init, SDL_INIT_GAMEPAD};
use sdl3_sys::joystick::{SDL_JoystickID, SDL_SetJoystickEventsEnabled};
use sdl3_sys::sensor::SDL_SENSOR_ACCEL;
use sdl3_sys::stdinc::SDL_free;

use crate::padmap::{Axis, Button, PadInput};
use crate::PLAYERS;

struct Slot {
    pad: *mut SDL_Gamepad,
    id: SDL_JoystickID,
    /// Its accelerometer: not asked for yet, on, or not there.
    accel: Accel,
}

#[derive(Clone, Copy, PartialEq)]
enum Accel {
    Unasked,
    On,
    None,
}

pub struct Pads {
    slots: Vec<Option<Slot>>,
    rescan: bool,
}

fn sdl_error() -> String {
    // SAFETY: SDL_GetError returns a valid, NUL-terminated string.
    unsafe { CStr::from_ptr(sdl3_sys::error::SDL_GetError()) }.to_string_lossy().into_owned()
}

fn button(b: Button) -> SDL_GamepadButton {
    match b {
        Button::South => SDL_GAMEPAD_BUTTON_SOUTH,
        Button::East => SDL_GAMEPAD_BUTTON_EAST,
        Button::West => SDL_GAMEPAD_BUTTON_WEST,
        Button::North => SDL_GAMEPAD_BUTTON_NORTH,
        Button::LeftTrigger => SDL_GAMEPAD_BUTTON_LEFT_SHOULDER,
        Button::RightTrigger => SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER,
        Button::Select => SDL_GAMEPAD_BUTTON_BACK,
        Button::Start => SDL_GAMEPAD_BUTTON_START,
        Button::Mode => SDL_GAMEPAD_BUTTON_GUIDE,
        Button::LeftThumb => SDL_GAMEPAD_BUTTON_LEFT_STICK,
        Button::RightThumb => SDL_GAMEPAD_BUTTON_RIGHT_STICK,
        Button::DPadUp => SDL_GAMEPAD_BUTTON_DPAD_UP,
        Button::DPadDown => SDL_GAMEPAD_BUTTON_DPAD_DOWN,
        Button::DPadLeft => SDL_GAMEPAD_BUTTON_DPAD_LEFT,
        Button::DPadRight => SDL_GAMEPAD_BUTTON_DPAD_RIGHT,
        // The triggers are axes (`value`).
        Button::LeftTrigger2 | Button::RightTrigger2 => SDL_GAMEPAD_BUTTON_INVALID,
    }
}

/// SDL's axis, and whether SDL's positive end is ours (SDL's y grows down).
fn axis(a: Axis) -> (SDL_GamepadAxis, bool) {
    match a {
        Axis::LeftStickX => (SDL_GAMEPAD_AXIS_LEFTX, true),
        Axis::LeftStickY => (SDL_GAMEPAD_AXIS_LEFTY, false),
        Axis::RightStickX => (SDL_GAMEPAD_AXIS_RIGHTX, true),
        Axis::RightStickY => (SDL_GAMEPAD_AXIS_RIGHTY, false),
    }
}

impl Pads {
    /// SDL's controllers, and the ones already connected; `None` (said on
    /// the console) if SDL can't start.
    pub fn new() -> Option<Self> {
        // SAFETY: plain SDL calls with NUL-terminated strings, before and
        // after SDL_Init on this thread.
        unsafe {
            // Read whether or not the game's window has the focus, as before.
            SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1".as_ptr());
            if !SDL_Init(SDL_INIT_GAMEPAD) {
                eprintln!("controllers unavailable: {}", sdl_error());
                return None;
            }
            SDL_SetJoystickEventsEnabled(false);
            SDL_SetGamepadEventsEnabled(false);
            SDL_SetEventEnabled(SDL_EVENT_GAMEPAD_ADDED.0, true);
        }
        Some(Self { slots: Vec::with_capacity(PLAYERS), rescan: true })
    }

    /// Reads the controllers' state; closes the ones that went away and
    /// opens new ones. Returns the new ones' slots and names.
    pub fn update(&mut self) -> Vec<(usize, String)> {
        let mut new = Vec::new();
        // SAFETY: SDL was started on this thread; every pointer used is one
        // SDL gave and still owns (closed ones are dropped from the slots).
        unsafe {
            SDL_UpdateGamepads();
            for slot in &mut self.slots {
                if slot.as_ref().is_some_and(|s| !SDL_GamepadConnected(s.pad)) {
                    SDL_CloseGamepad(slot.take().unwrap().pad);
                    self.rescan = true;
                }
            }
            let added = SDL_EVENT_GAMEPAD_ADDED.0;
            if SDL_HasEvent(added) {
                SDL_FlushEvent(added);
                self.rescan = true;
            }
            if !std::mem::take(&mut self.rescan) {
                return new;
            }
            let mut count = 0;
            let ids = SDL_GetGamepads(&mut count);
            if ids.is_null() {
                self.rescan = true;
                return new;
            }
            for &id in std::slice::from_raw_parts(ids, count.max(0) as usize) {
                if self.slots.iter().flatten().any(|s| s.id == id) {
                    continue;
                }
                let free = self.slots.iter().position(Option::is_none);
                if free.is_none() && self.slots.len() >= PLAYERS {
                    break;
                }
                let pad = SDL_OpenGamepad(id);
                if pad.is_null() {
                    self.rescan = true;
                    eprintln!("controller {}: {}", id.0, sdl_error());
                    continue;
                }
                let slot = Slot { pad, id, accel: Accel::Unasked };
                let at = match free {
                    Some(i) => {
                        self.slots[i] = Some(slot);
                        i
                    }
                    None => {
                        self.slots.push(Some(slot));
                        self.slots.len() - 1
                    }
                };
                let name = SDL_GetGamepadName(pad);
                let mut name = if name.is_null() { "controller".to_string() } else { CStr::from_ptr(name as *const c_char).to_string_lossy().into_owned() };
                if SDL_GamepadHasSensor(pad, SDL_SENSOR_ACCEL) {
                    name.push_str(", motion sensors");
                }
                new.push((at, name));
            }
            SDL_free(ids.cast());
        }
        new
    }

    fn pad(&self, slot: usize) -> Option<*mut SDL_Gamepad> {
        self.slots.get(slot)?.as_ref().map(|s| s.pad)
    }

    pub fn connected(&self, slot: usize) -> bool {
        self.pad(slot).is_some()
    }

    pub fn any_connected(&self) -> bool {
        self.slots.iter().any(Option::is_some)
    }

    /// How far `p` is pushed on the controller in `slot`, 0 to 1.
    pub fn value(&self, slot: usize, p: PadInput) -> f32 {
        let Some(pad) = self.pad(slot) else { return 0.0 };
        let read = |a| f32::from(unsafe { SDL_GetGamepadAxis(pad, a) }) / 32767.0;
        // SAFETY: `pad` is an open gamepad of this thread's SDL.
        match p {
            PadInput::Button(Button::LeftTrigger2) => read(SDL_GAMEPAD_AXIS_LEFT_TRIGGER).clamp(0.0, 1.0),
            PadInput::Button(Button::RightTrigger2) => read(SDL_GAMEPAD_AXIS_RIGHT_TRIGGER).clamp(0.0, 1.0),
            PadInput::Button(b) => f32::from(u8::from(unsafe { SDL_GetGamepadButton(pad, button(b)) })),
            PadInput::Stick(a, positive) => {
                let (a, same) = axis(a);
                let v = read(a).clamp(-1.0, 1.0);
                if positive == same {
                    v.max(0.0)
                } else {
                    (-v).max(0.0)
                }
            }
        }
    }

    /// Runs the controller's motors (0 for both stops them) for at most
    /// `ms`; false if it has none.
    pub fn rumble(&self, slot: usize, low: u16, high: u16, ms: u32) -> bool {
        // SAFETY: an open gamepad of this thread's SDL.
        self.pad(slot).is_some_and(|pad| unsafe { SDL_RumbleGamepad(pad, low, high, ms) })
    }

    /// The controller's accelerometer (m/s², gravity included: x to its
    /// right, y up out of its face, z towards the player), switched on the
    /// first time it is asked for; `None` without one.
    pub fn accel(&mut self, slot: usize) -> Option<[f32; 3]> {
        let s = self.slots.get_mut(slot)?.as_mut()?;
        // SAFETY: an open gamepad of this thread's SDL; `a` holds 3 floats.
        unsafe {
            if s.accel == Accel::Unasked {
                // One that fails to switch on is asked again next time.
                if !SDL_GamepadHasSensor(s.pad, SDL_SENSOR_ACCEL) {
                    s.accel = Accel::None;
                } else if SDL_SetGamepadSensorEnabled(s.pad, SDL_SENSOR_ACCEL, true) {
                    s.accel = Accel::On;
                }
            }
            if s.accel != Accel::On {
                return None;
            }
            let mut a = [0.0f32; 3];
            SDL_GetGamepadSensorData(s.pad, SDL_SENSOR_ACCEL, a.as_mut_ptr(), 3).then_some(a)
        }
    }
}

impl Drop for Pads {
    fn drop(&mut self) {
        for s in self.slots.drain(..).flatten() {
            // SAFETY: an open gamepad of this thread's SDL, closed once.
            unsafe { SDL_CloseGamepad(s.pad) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::IrPointer;
    use crate::tests::allocations;
    use crate::Inputs;
    use hle_ios::wiimote::button;
    use sdl3_sys::joystick::{
        SDL_AttachVirtualJoystick, SDL_DetachVirtualJoystick, SDL_SetJoystickVirtualAxis,
        SDL_SetJoystickVirtualButton, SDL_VirtualJoystickDesc, SDL_JOYSTICK_TYPE_GAMEPAD,
    };
    use std::time::Duration;

    struct VirtualPad(SDL_JoystickID);

    impl VirtualPad {
        fn new() -> Self {
            let desc = SDL_VirtualJoystickDesc {
                version: std::mem::size_of::<SDL_VirtualJoystickDesc>() as u32,
                r#type: SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16,
                naxes: 4,
                nbuttons: 4,
                axis_mask: 0b1111,
                button_mask: 15,
                name: c"Input test gamepad".as_ptr(),
                ..Default::default()
            };
            let id = unsafe { SDL_AttachVirtualJoystick(&desc) };
            assert_ne!(id.0, 0);
            Self(id)
        }
    }

    impl Drop for VirtualPad {
        fn drop(&mut self) {
            unsafe { SDL_DetachVirtualJoystick(self.0) };
        }
    }

    #[test]
    fn four_virtual_gamepads_poll_without_allocating_and_reuse_only_the_vacant_slot() {
        let mut inputs = Inputs::new();
        assert!(
            inputs.pads.is_some(),
            "SDL needs to initialize for the virtual joystick fixture"
        );
        if inputs.pad_connected() {
            eprintln!(
                "virtual joystick fixture requires all four slots; physical gamepads are connected"
            );
            return;
        }
        let mut virtual_pads: [Option<VirtualPad>; PLAYERS] =
            std::array::from_fn(|_| Some(VirtualPad::new()));
        assert!(inputs.poll().iter().all(|input| input.connected));
        let pad_ids = |inputs: &Inputs| {
            std::array::from_fn::<_, PLAYERS, _>(|slot| {
                inputs.pads.as_ref().unwrap().slots[slot]
                    .as_ref()
                    .map(|pad| pad.id.0)
            })
        };
        let original = pad_ids(&inputs);
        for index in [0, 1, 3] {
            let pad = inputs.pads.as_ref().unwrap().pad(index).unwrap();
            assert!(unsafe { SDL_SetJoystickVirtualButton(SDL_GetGamepadJoystick(pad), 0, true) });
        }
        let initial = inputs.poll();
        assert!(initial[0].buttons & button::TWO != 0);
        assert_eq!(initial[0], initial[1]);
        assert_ne!(initial[1], initial[2]);
        assert_eq!(initial[1], initial[3]);
        assert_eq!(
            allocations(|| {
                for _ in 0..60 {
                    assert_eq!(inputs.poll(), initial);
                }
            }),
            0
        );
        inputs.set_pad_profiles(
            crate::padmap::Padmap::default(),
            [false, true, false, false],
        );
        let profiled = inputs.poll();
        assert_eq!(profiled[0].buttons, button::TWO);
        assert_eq!(profiled[1].buttons, button::ONE);
        assert_eq!(profiled[2].buttons, 0);
        assert_eq!(profiled[3].buttons, button::TWO);
        drop(virtual_pads[1].take());
        assert_eq!(inputs.poll()[1].buttons, 0);
        assert_eq!(pad_ids(&inputs)[1], None);
        virtual_pads[1] = Some(VirtualPad::new());
        assert_eq!(inputs.poll()[1].buttons, 0);
        let updated = pad_ids(&inputs);
        assert_eq!(
            updated[1],
            virtual_pads[1].as_ref().map(|VirtualPad(id)| id.0)
        );
        for i in [0, 2, 3] {
            assert_eq!(updated[i], original[i]);
        }
        for (slot, axis, value) in [
            (1, SDL_GAMEPAD_AXIS_RIGHTX, i16::MIN),
            (2, SDL_GAMEPAD_AXIS_RIGHTY, i16::MAX),
            (3, SDL_GAMEPAD_AXIS_RIGHTX, i16::MAX),
        ] {
            let pad = inputs.pads.as_ref().unwrap().pad(slot).unwrap();
            assert!(unsafe {
                SDL_SetJoystickVirtualAxis(SDL_GetGamepadJoystick(pad), axis.0, value)
            });
        }
        inputs.poll();
        assert_eq!(inputs.ir_pointers(), [None; PLAYERS]);
        inputs.enable_ir_pointer();
        inputs.poll_at(inputs.last_ir_poll + Duration::from_millis(50));
        assert_eq!(
            inputs.ir_pointers(),
            [
                None,
                IrPointer::new(0.45, 0.5),
                IrPointer::new(0.5, 0.55),
                IrPointer::new(0.55, 0.5),
            ]
        );
        let queued = VirtualPad::new();
        inputs.poll();
        assert_eq!(pad_ids(&inputs), updated, "a fifth controller cannot evict a player");
        drop(virtual_pads[2].take());
        let frame = inputs.poll();
        assert_eq!(frame[2].buttons, 0);
        let after = pad_ids(&inputs);
        assert_eq!(after[2], Some(queued.0.0));
        assert_eq!(inputs.ir_pointers()[2], None);
        for i in [0, 1, 3] {
            assert_eq!(after[i], updated[i]);
        }
    }
}
