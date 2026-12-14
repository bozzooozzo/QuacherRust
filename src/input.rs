//! Controller polling shared by the game loop.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub connected: bool,
    pub move_x: f32,
    pub move_y: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub jump: bool,
    pub fire: bool,
    pub alt_fire: bool,
    pub next_weapon: bool,
}

#[cfg(not(target_os = "android"))]
pub struct Controller {
    gilrs: Option<gilrs::Gilrs>,
    active: Option<gilrs::GamepadId>,
    last_next_weapon: bool,
}

#[cfg(not(target_os = "android"))]
impl Controller {
    pub fn new() -> Self {
        Self { gilrs: gilrs::Gilrs::new().ok(), active: None, last_next_weapon: false }
    }

    pub fn poll(&mut self) -> State {
        use gilrs::{Axis, Button, EventType};
        let Some(gilrs) = self.gilrs.as_mut() else { return State::default(); };
        while let Some(event) = gilrs.next_event() {
            gilrs.update(&event);
            match event.event {
                EventType::Connected => self.active = Some(event.id),
                EventType::Disconnected if self.active == Some(event.id) => self.active = None,
                _ => {}
            }
        }
        if self.active.is_none() {
            self.active = gilrs.gamepads().find(|(_, pad)| pad.is_connected()).map(|(id, _)| id);
        }
        let Some(id) = self.active else { return State::default(); };
        let pad = gilrs.gamepad(id);
        if !pad.is_connected() {
            self.active = None;
            return State::default();
        }
        let next_weapon = pad.is_pressed(Button::RightTrigger);
        let next_weapon_pressed = next_weapon && !self.last_next_weapon;
        self.last_next_weapon = next_weapon;
        let deadzone = |v: f32| if v.abs() < 0.18 { 0.0 } else { v.signum() * ((v.abs() - 0.18) / 0.82) };
        State {
            connected: true,
            move_x: deadzone(pad.value(Axis::LeftStickX)),
            move_y: deadzone(pad.value(Axis::LeftStickY)),
            look_x: deadzone(pad.value(Axis::RightStickX)),
            look_y: deadzone(pad.value(Axis::RightStickY)),
            jump: pad.is_pressed(Button::South),
            fire: pad.is_pressed(Button::RightTrigger2),
            alt_fire: pad.is_pressed(Button::LeftTrigger2),
            next_weapon: next_weapon_pressed,
        }
    }
}

#[cfg(target_os = "android")]
pub struct Controller;

#[cfg(target_os = "android")]
impl Controller {
    pub fn new() -> Self { Self }
    /// Android gamepad events will be supplied by the native backend integration.
    pub fn poll(&mut self) -> State { State::default() }
}
