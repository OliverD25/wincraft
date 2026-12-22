//! What WinCraft says about marks: in the strip, in a balloon and in the
//! palette.

use crate::core::app::app;

/// What WinCraft says after "Mark all as seen" for `count` marked windows,
/// when Windows was told that `stopped` windows stopped flashing. Whether a
/// taskbar button lost its orange cannot be read, so the line does not say.
pub fn marked_line(count: usize, stopped: usize) -> String {
    match count {
        0 if stopped > 0 => app()
            .words("No orange cards. WinCraft asked the taskbar to clear its orange.")
            .into_owned(),
        0 => "No windows to mark as seen".to_string(),
        1 => "Marked 1 window as seen".to_string(),
        n => format!("Marked {n} windows as seen"),
    }
}

/// What WinCraft says after the undo. The taskbar cannot be made to flash
/// again, so the line says so.
pub const UNDONE_LINE: &str = "Orange frames are back. The taskbar stays as it is.";

/// The second line of the palette command.
pub fn palette_subtitle(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("1 window wants attention".to_string()),
        n => Some(format!("{n} windows want attention")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_name_the_count() {
        assert_eq!(marked_line(0, 0), "No windows to mark as seen");
        assert_eq!(
            marked_line(0, 5),
            "No orange cards. WinCraft asked the taskbar to clear its orange."
        );
        assert_eq!(marked_line(1, 5), "Marked 1 window as seen");
        assert_eq!(marked_line(9, 0), "Marked 9 windows as seen");
        assert_eq!(palette_subtitle(0), None);
        assert_eq!(palette_subtitle(1).unwrap(), "1 window wants attention");
        assert_eq!(palette_subtitle(9).unwrap(), "9 windows want attention");
    }
}
