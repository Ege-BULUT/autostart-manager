//! Line icons in the Fluent style Windows 11 uses (16-point grid, 1.25 stroke).

use rune::Icon;

macro_rules! icon {
    ($id:ident, $name:literal, $body:literal) => {
        pub static $id: Icon = Icon { name: $name, view: 16.0, body: $body };
    };
}

icon!(MENU, "asm-menu", r#"<path d="M2.5 4H13.5M2.5 8H13.5M2.5 12H13.5" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/>"#);
icon!(
    STARTUP,
    "asm-startup",
    r#"<path d="M8 2.2C10.4 3.4 11.6 5.6 11.4 8.4L12.9 10.1L11.1 12.5L9.9 11.3H6.1L4.9 12.5L3.1 10.1L4.6 8.4C4.4 5.6 5.6 3.4 8 2.2Z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/><circle cx="8" cy="6.6" r="1.3" stroke="currentColor" stroke-width="1.1" fill="none"/><path d="M7 13.2L8 14.4L9 13.2" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);
icon!(
    PROCESSES,
    "asm-processes",
    r#"<rect x="2.5" y="2.5" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.2" fill="none"/><rect x="9" y="2.5" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.2" fill="none"/><rect x="2.5" y="9" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.2" fill="none"/><rect x="9" y="9" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.2" fill="none"/>"#
);
icon!(
    SETTINGS,
    "asm-settings",
    r#"<circle cx="8" cy="8" r="2" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M8 1.8V3.4M8 12.6V14.2M14.2 8H12.6M3.4 8H1.8M12.4 3.6L11.2 4.8M4.8 11.2L3.6 12.4M12.4 12.4L11.2 11.2M4.8 4.8L3.6 3.6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/><circle cx="8" cy="8" r="4.6" stroke="currentColor" stroke-width="1.2" fill="none"/>"#
);
icon!(
    REFRESH,
    "asm-refresh",
    r#"<path d="M13 8A5 5 0 1 1 11.5 4.4" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" fill="none"/><path d="M11.8 1.9V4.7H9" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);
icon!(
    ENABLE,
    "asm-enable",
    r#"<circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M5.6 8.1L7.3 9.8L10.5 6.4" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);
icon!(
    DISABLE,
    "asm-disable",
    r#"<circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M4 12L12 4" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#
);
icon!(
    FOLDER,
    "asm-folder",
    r#"<path d="M2.2 4.6C2.2 3.9 2.7 3.4 3.4 3.4H6.2L7.6 4.8H12.6C13.3 4.8 13.8 5.3 13.8 6V11.6C13.8 12.3 13.3 12.8 12.6 12.8H3.4C2.7 12.8 2.2 12.3 2.2 11.6Z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/>"#
);
icon!(
    SOURCE,
    "asm-source",
    r#"<path d="M6 4.5L2.5 8L6 11.5M10 4.5L13.5 8L10 11.5" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);
icon!(
    END_TASK,
    "asm-end-task",
    r#"<circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M6 6L10 10M10 6L6 10" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/>"#
);
icon!(
    COPY,
    "asm-copy",
    r#"<rect x="5.2" y="5.2" width="8" height="8" rx="1.4" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M10.8 3.6V3.4C10.8 2.9 10.4 2.6 9.9 2.6H3.6C3.1 2.6 2.7 3 2.7 3.5V9.8C2.7 10.3 3.1 10.7 3.6 10.7H3.8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" fill="none"/>"#
);
icon!(
    EYE_OFF,
    "asm-hidden",
    r#"<path d="M2 8C3.4 5.4 5.5 4 8 4C10.5 4 12.6 5.4 14 8C12.6 10.6 10.5 12 8 12C5.5 12 3.4 10.6 2 8Z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/><circle cx="8" cy="8" r="1.8" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M3 13L13 3" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#
);
icon!(
    INFO,
    "asm-info",
    r#"<circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M8 7.2V11" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/><circle cx="8" cy="5.1" r="0.8" fill="currentColor"/>"#
);
icon!(
    SHIELD,
    "asm-shield",
    r#"<path d="M8 1.9L13 3.8V7.6C13 10.6 10.9 12.9 8 14.1C5.1 12.9 3 10.6 3 7.6V3.8Z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/>"#
);
icon!(
    CLOSE_PANE,
    "asm-close-pane",
    r#"<path d="M4.5 4.5L11.5 11.5M11.5 4.5L4.5 11.5" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/>"#
);
