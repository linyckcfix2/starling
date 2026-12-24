use mod_api::{
    CalculatePlayerTurnEvent, ClientHost, Hooks, Host, Registrar, RegistrationContext, SettingSpec,
    SettingValue,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, RwLock};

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
static TOUCH_LOOK_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn settings() -> TouchLookSettings {
    *SETTINGS.read().expect("raw touch look settings lock")
}

pub fn set_touch_look_active(active: bool) {
    TOUCH_LOOK_ACTIVE.store(active, Ordering::Release);
}

pub fn touch_look_active() -> bool {
    TOUCH_LOOK_ACTIVE.load(Ordering::Acquire)
}

fn update_setting(key: &str, value: SettingValue) {
    let mut settings = SETTINGS.write().expect("raw touch look settings lock");
    apply_setting(&mut settings, key, value);
}

fn apply_setting(settings: &mut TouchLookSettings, key: &str, value: SettingValue) {
    match (key, value) {
        ("enabled", SettingValue::Toggle(enabled)) => settings.enabled = enabled,
        ("touch_yaw", SettingValue::Range(touch_yaw)) => settings.touch_yaw = touch_yaw,
        ("touch_pitch", SettingValue::Range(touch_pitch)) => settings.touch_pitch = touch_pitch,
        _ => {}
    }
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

pub fn scale_touch_angles(angles: [f32; 2], touch_yaw: f64, touch_pitch: f64) -> [f32; 2] {
    [
        angles[0] * (touch_yaw / 0.15) as f32,
        angles[1] * (touch_pitch / 0.15) as f32,
    ]
}

#[derive(Default)]
struct RawTouchLook;

#[mod_api::sunrise_mod]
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

    fn setting_changed(&self, _: &dyn Host, mod_id: &str, key: &str, value: SettingValue) {
        if mod_id == "raw_touch_look" {
            update_setting(key, value);
        }
    }

    fn calculate_player_turn(&self, _: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        if touch_look_active() {
            event.sensitivity = 0.5;
            event.cinematic = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TouchLookSettings, apply_setting, direct_angles, scale_touch_angles};
    use mod_api::SettingValue;

    #[test]
    fn direct_angles_scale_physical_pixels_linearly_and_honor_inversion() {
        let [yaw, pitch] = direct_angles([0.1, 0.2], 1000, 500, 0.5, 0.25, false, true);
        assert!((yaw - 50.0).abs() < 1e-6);
        assert!((pitch + 25.0).abs() < 1e-6);
    }

    #[test]
    fn touch_look_applies_independent_axis_scales() {
        let [yaw, pitch] = scale_touch_angles([0.15, 0.15], 0.4, 0.1);
        assert!((yaw - 0.4).abs() < 1e-6);
        assert!((pitch - 0.1).abs() < 1e-6);
    }

    #[test]
    fn setting_updates_are_applied_by_key_and_kind() {
        let mut settings = TouchLookSettings::default();
        apply_setting(&mut settings, "enabled", SettingValue::Toggle(false));
        apply_setting(&mut settings, "touch_yaw", SettingValue::Range(0.37));
        apply_setting(&mut settings, "touch_pitch", SettingValue::Range(0.22));

        assert!(!settings.enabled);
        assert_eq!(settings.touch_yaw, 0.37);
        assert_eq!(settings.touch_pitch, 0.22);
    }
}
