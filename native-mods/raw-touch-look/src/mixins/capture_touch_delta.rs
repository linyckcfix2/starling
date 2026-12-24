fn capture_touch_delta(
    game: &mut crate::game::ClientGame<'_>,
    delta: [f32; 2],
    width: u32,
    height: u32,
    settings: &sunrise_client::android_controls::Settings,
    mouse_sensitivity: f32,
    invert_x: bool,
    invert_y: bool,
    zoom_scale: f32,
    operation: impl FnOnce(
        [f32; 2],
        u32,
        u32,
        &sunrise_client::android_controls::Settings,
        f32,
        bool,
        bool,
        f32,
    ) -> [f32; 2],
) -> [f32; 2] {
    let raw_settings = mod_raw_touch_look::settings();
    if !raw_settings.enabled
        || game.client.screen != Screen::Playing
        || game.player.is_none()
        || game.pad_in_menu()
        || game.client.mobile.ui.floating_menu
        || game.client.mobile.ui.virtual_mouse
    {
        return operation(
            delta,
            width,
            height,
            settings,
            mouse_sensitivity,
            invert_x,
            invert_y,
            zoom_scale,
        );
    }

    let [yaw, pitch] = mod_raw_touch_look::direct_angles(
        delta,
        width,
        height,
        raw_settings.touch_yaw,
        raw_settings.touch_pitch,
        invert_x,
        invert_y || settings.invert_y,
    );
    let angles = [yaw as f32, pitch as f32];
    if angles.iter().all(|angle| angle.is_finite()) {
        angles
    } else {
        operation(
            delta,
            width,
            height,
            settings,
            mouse_sensitivity,
            invert_x,
            invert_y,
            zoom_scale,
        )
    }
}
