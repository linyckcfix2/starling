fn touch_scope_begin(game: &mut Game<'_>) {
    let settings = mod_raw_touch_look::settings();
    let active = settings.enabled
        && game.client.screen == Screen::Playing
        && game.player.is_some()
        && !game.pad_in_menu()
        && !game.client.mobile.ui.floating_menu
        && !game.client.mobile.ui.virtual_mouse;
    mod_raw_touch_look::set_touch_look_active(active);
}
