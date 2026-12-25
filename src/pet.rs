//! Layout and schedule constants for the desktop pet. The characters themselves are the
//! spritesheet pets in `pet_sheet`.

/// Size of the pet itself, also the window size while no panel is open.
pub const PET_W: f32 = 132.0;
pub const PET_H: f32 = 132.0;
/// Size of the floating window while the input card or reminder bubble is showing.
pub const EXPANDED_W: f32 = 396.0;
pub const EXPANDED_H: f32 = 300.0;
/// The pet lives on the right of the expanded window, leaving room for the card on the left.
pub const EXPANDED_PET_X: f32 = EXPANDED_W - PET_W - 4.0;
/// Morning reminders start at 09:00 local time.
pub const REMIND_MINUTES: u32 = 9 * 60;

/// Whether the pet should show the morning reminder now: once a day, at or after 09:00.
pub fn reminder_due(last: Option<&str>, today: &str, minutes: u32) -> bool {
    minutes >= REMIND_MINUTES && last != Some(today)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reminder_is_due_once_a_day_from_nine() {
        assert!(!reminder_due(None, "2026-12-24", 8 * 60 + 59));
        assert!(reminder_due(None, "2026-12-24", 9 * 60));
        assert!(reminder_due(None, "2026-12-24", 17 * 60));
        assert!(!reminder_due(Some("2026-12-24"), "2026-12-24", 10 * 60));
        assert!(reminder_due(Some("2026-12-23"), "2026-12-24", 10 * 60));
    }
}
