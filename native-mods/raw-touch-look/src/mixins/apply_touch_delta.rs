fn apply_touch_delta(game: &mut Game<'_>) {
    let angles = mod_raw_touch_look::take(game as *mut _ as usize);
    let settings = mod_raw_touch_look::settings();
    if !settings.enabled
        || game.screen != Screen::Playing
        || game.player.is_none()
        || game.pad_in_menu()
        || game.studio.flying()
        || game.mobile.ui.floating_menu
        || game.mobile.ui.virtual_mouse
    {
        return;
    }

    let pitch = mod_raw_touch_look::clamped_pitch_delta(f64::from(game.pitch), angles[1]);
    if angles[0] != 0.0 || pitch != 0.0 {
        game.tutorial.mouse(angles[0], pitch);
        game.turn_player(angles[0] / 0.15, pitch / 0.15);
    }
}
