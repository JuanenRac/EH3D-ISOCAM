// =============================================================================
// EH3D-ISOCAM - tests/window_settings.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window works with the settings of the configuration file that is opened in it, not only with the factory ones.

use eh3d_isocam::lang::Lang;
use eh3d_isocam::window::{Status, Window};

#[test]
fn a_configuration_file_sets_the_parameters_of_the_window() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("window_settings");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = dir.join("machine.cfg");
    std::fs::write(
        &cfg,
        "fine_tool_mm = 0.33\ntab_count = 0\nexcellon_format = 2.4\nplot_outline = yes\n",
    )
    .unwrap();

    let mut window = Window::new(Lang::En);
    assert!(window.open_dropped(&cfg), "{:?}", window.status);
    assert_eq!(
        window.status,
        Status::SettingsOpened("machine.cfg".to_string())
    );
    let s = window.settings().unwrap();
    assert_eq!((s.fine_tool_mm, s.tab_count), (0.33, 0));
    // a setting with no box of its own is kept as well
    assert!(window.plot_outline && s.plot_outline);
    assert!(s.excellon_format != eh3d_isocam::config::Settings::default().excellon_format);

    std::fs::write(&cfg, "no_such_key = 1\n").unwrap();
    assert!(!window.open_dropped(&cfg));
    assert!(
        matches!(window.status, Status::Failed(_)),
        "{:?}",
        window.status
    );
    assert_eq!(window.settings().unwrap().fine_tool_mm, 0.33);
}
