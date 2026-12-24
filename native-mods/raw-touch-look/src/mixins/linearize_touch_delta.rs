fn linearize_touch_delta(value: &mut [f32; 2]) {
    if !mod_raw_touch_look::touch_look_active() || !value.iter().all(|axis| axis.is_finite()) {
        return;
    }

    let settings = mod_raw_touch_look::settings();
    *value =
        mod_raw_touch_look::scale_touch_angles(*value, settings.touch_yaw, settings.touch_pitch);
}
