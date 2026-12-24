fn linear_touch_args(
    args: (
        [f32; 2],
        u32,
        u32,
        &sunrise_client::android_controls::Settings,
        f32,
        bool,
        bool,
        f32,
    ),
) -> (
    [f32; 2],
    u32,
    u32,
    &sunrise_client::android_controls::Settings,
    f32,
    bool,
    bool,
    f32,
) {
    if !mod_raw_touch_look::touch_look_active() {
        return args;
    }

    let raw_settings = mod_raw_touch_look::settings();
    let (delta, width, height, settings, _, invert_x, invert_y, _) = args;
    let angles = mod_raw_touch_look::direct_angles(
        delta,
        width,
        height,
        raw_settings.touch_yaw,
        raw_settings.touch_pitch,
        invert_x,
        invert_y || settings.invert_y,
    );
    if !angles
        .iter()
        .all(|angle| angle.is_finite() && (*angle as f32).is_finite())
    {
        return args;
    }
    let delta = mod_raw_touch_look::scale_touch_delta(
        delta,
        raw_settings.touch_yaw,
        raw_settings.touch_pitch,
    );

    (
        delta,
        width.max(1),
        height.max(1),
        settings,
        0.5,
        invert_x,
        invert_y,
        1.0,
    )
}
