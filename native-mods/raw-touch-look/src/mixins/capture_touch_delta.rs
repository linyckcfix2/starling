fn capture_touch_delta(
    game: &mut Game<'_>,
    delta: [f32; 2],
    width: u32,
    height: u32,
    settings: &horizon_client::android_controls::Settings,
    mouse_sensitivity: f32,
    invert_x: bool,
    invert_y: bool,
    zoom_scale: f32,
    operation: impl FnOnce(
        [f32; 2],
        u32,
        u32,
        &horizon_client::android_controls::Settings,
        f32,
        bool,
        bool,
        f32,
    ) -> [f32; 2],
) -> [f32; 2] {
    let raw_settings = mod_raw_touch_look::settings();
    if !raw_settings.enabled
        || game.screen != Screen::Playing
        || game.player.is_none()
        || game.pad_in_menu()
        || game.studio.flying()
        || game.mobile.ui.floating_menu
        || game.mobile.ui.virtual_mouse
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

    let angles = mod_raw_touch_look::direct_angles(
        delta,
        width,
        height,
        raw_settings.touch_yaw,
        raw_settings.touch_pitch,
        invert_x,
        invert_y || settings.invert_y,
    );
    mod_raw_touch_look::accumulate(game as *mut _ as usize, angles);
    [0.0, 0.0]
}
