use mod_api::{ClientHost, ClientTickPreEvent, Hooks, Registrar, RegistrationContext, SettingSpec};
use std::sync::{LazyLock, Mutex, RwLock};

#[derive(Clone, Copy)]
pub struct TouchLookSettings {
    pub enabled: bool,
    pub touch_yaw: f64,
    pub touch_pitch: f64,
}

impl Default for TouchLookSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            touch_yaw: 0.15,
            touch_pitch: 0.15,
        }
    }
}

static SETTINGS: LazyLock<RwLock<TouchLookSettings>> =
    LazyLock::new(|| RwLock::new(TouchLookSettings::default()));
static FRAME_DELTAS: LazyLock<Mutex<std::collections::HashMap<usize, [f64; 2]>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

pub fn settings() -> TouchLookSettings {
    *SETTINGS.read().expect("raw touch look settings lock")
}

fn update_settings(settings: TouchLookSettings) {
    *SETTINGS.write().expect("raw touch look settings lock") = settings;
}

pub fn direct_angles(
    delta: [f32; 2],
    width: u32,
    height: u32,
    touch_yaw: f64,
    touch_pitch: f64,
    invert_x: bool,
    invert_y: bool,
) -> [f64; 2] {
    let x_sign = if invert_x { -1.0 } else { 1.0 };
    let y_sign = if invert_y { -1.0 } else { 1.0 };
    [
        f64::from(delta[0]) * f64::from(width.max(1)) * touch_yaw * x_sign,
        f64::from(delta[1]) * f64::from(height.max(1)) * touch_pitch * y_sign,
    ]
}

pub fn accumulate(game: usize, angles: [f64; 2]) {
    if !angles[0].is_finite() || !angles[1].is_finite() {
        return;
    }
    let mut deltas = FRAME_DELTAS
        .lock()
        .expect("raw touch look frame buffer lock");
    let pending = deltas.entry(game).or_default();
    pending[0] += angles[0];
    pending[1] += angles[1];
}

pub fn take(game: usize) -> [f64; 2] {
    FRAME_DELTAS
        .lock()
        .expect("raw touch look frame buffer lock")
        .remove(&game)
        .unwrap_or([0.0, 0.0])
}

pub fn clamped_pitch_delta(current_pitch: f64, delta: f64) -> f64 {
    (current_pitch + delta).clamp(-90.0, 90.0) - current_pitch
}

#[derive(Default)]
struct RawTouchLook;

#[mod_api::horizon_mod]
impl Hooks for RawTouchLook {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar
            .register_setting(
                SettingSpec::toggle("enabled", "setting.raw_touch_look.enabled", true)
                    .tooltip("setting.raw_touch_look.enabled.tooltip"),
            )
            .expect("register raw touch look toggle");
        registrar
            .register_setting(
                SettingSpec::range(
                    "touch_yaw",
                    "setting.raw_touch_look.touch_yaw",
                    0.0,
                    0.5,
                    0.01,
                    0.15,
                )
                .tooltip("setting.raw_touch_look.touch_yaw.tooltip"),
            )
            .expect("register raw touch yaw setting");
        registrar
            .register_setting(
                SettingSpec::range(
                    "touch_pitch",
                    "setting.raw_touch_look.touch_pitch",
                    0.0,
                    0.5,
                    0.01,
                    0.15,
                )
                .tooltip("setting.raw_touch_look.touch_pitch.tooltip"),
            )
            .expect("register raw touch pitch setting");
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        update_settings(TouchLookSettings {
            enabled: host
                .setting_bool("enabled")
                .expect("raw touch look enabled setting was registered"),
            touch_yaw: host
                .setting_f64("touch_yaw")
                .expect("raw touch yaw setting was registered"),
            touch_pitch: host
                .setting_f64("touch_pitch")
                .expect("raw touch pitch setting was registered"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{accumulate, clamped_pitch_delta, direct_angles, take};

    #[test]
    fn direct_angles_scale_physical_pixels_linearly_and_honor_inversion() {
        let [yaw, pitch] = direct_angles([0.1, 0.2], 1000, 500, 0.5, 0.25, false, true);
        assert!((yaw - 50.0).abs() < 1e-6);
        assert!((pitch + 25.0).abs() < 1e-6);
    }

    #[test]
    fn frame_buffer_accumulates_by_game_and_drains_after_reading() {
        accumulate(0x101, [3.0, -4.0]);
        accumulate(0x101, [2.0, 1.0]);
        accumulate(0x202, [9.0, 9.0]);

        assert_eq!(take(0x101), [5.0, -3.0]);
        assert_eq!(take(0x101), [0.0, 0.0]);
        assert_eq!(take(0x202), [9.0, 9.0]);
    }

    #[test]
    fn pitch_delta_never_moves_the_view_past_vertical() {
        assert_eq!(clamped_pitch_delta(85.0, 20.0), 5.0);
        assert_eq!(clamped_pitch_delta(-89.0, -10.0), -1.0);
        assert_eq!(clamped_pitch_delta(0.0, 20.0), 20.0);
    }
}
