//! German locale (Saarland pilot, §5.14): date/place line patterns of §5.4.3
//! (`Sa, 12.06.2027, 14:00–18:00 Uhr`, `Sa, 12.06.2027 (ganztägig)`), status
//! prefixes (`❌ Abgesagt`, `⏳ Verschoben (bisher: …)`), category labels of
//! §5.9.6, the RSS title date of §5.9.5 (`12.06.2027 – …`) and the built-in
//! self-declaration of §5.11.1. All German server-generated text lives in
//! this module (and its tests).
//!
//! Spec: §5.14, §5.4.3, §5.9.5, §5.9.6, §5.11.1

use crate::domain::category::Category;

/// Weekday abbreviations, index = `chrono::Weekday::num_days_from_monday()`
/// (0 = Monday).
///
/// Spec: §5.4.3 date/place line
pub const WEEKDAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

/// Suffix after a time of day: ` Uhr`.
///
/// Spec: §5.4.3 date/place line
pub const TIME_SUFFIX: &str = " Uhr";

/// "ganztägig" marker for all-day events.
///
/// Spec: §5.4.3 date/place line
pub const ALL_DAY: &str = "ganztägig";

/// Status prefix of a cancelled event.
///
/// Spec: §5.4.3 status prefixes
pub const CANCELLED: &str = "❌ Abgesagt";

/// Status prefix of a postponed event.
///
/// Spec: §5.4.3 status prefixes
pub const POSTPONED: &str = "⏳ Verschoben";

/// "bisher: " before the previous start time of a postponed event.
///
/// Spec: §5.4.3 status prefixes
pub const POSTPONED_WAS: &str = "bisher: ";

/// Category labels in the order of `Category::ALL` (§5.9.6 `de` column).
///
/// Spec: §5.9.6
pub const CATEGORY_LABELS: [&str; 13] = [
    "Sport",
    "Musik",
    "Kultur & Theater",
    "Feuerwehr & Rettung",
    "Soziales & Gesundheit",
    "Natur & Umwelt",
    "Heimat & Brauchtum",
    "Kirche & Religion",
    "Jugend & Familie",
    "Bildung & Wissenschaft",
    "Hobby & Freizeit",
    "Politik & Bürgerinitiativen",
    "Sonstiges",
];

/// Label of a category in this locale.
///
/// Spec: §5.9.6
pub fn category_label(category: Category) -> &'static str {
    let index = Category::ALL
        .iter()
        .position(|c| *c == category)
        .unwrap_or(Category::ALL.len() - 1);
    CATEGORY_LABELS[index]
}

/// Built-in self-declaration text of the Saarland pilot (§5.11.1), used
/// when `[legal] declaration_path` has no file.
///
/// Spec: §5.11.1
pub const DECLARATION: &str = "Wir sind ein Verein mit Sitz im Saarland. Ich bin berechtigt, \
     den Verein im Internet zu vertreten. Die Angaben sind richtig. Der Verein verfolgt keine \
     verfassungsfeindlichen oder strafbaren Zwecke und akzeptiert die Nutzungsregeln. Die \
     eingegebenen Kontaktdaten dürfen veröffentlicht werden.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_complete() {
        assert_eq!(WEEKDAYS.len(), 7);
        assert_eq!(CATEGORY_LABELS.len(), Category::ALL.len());
        for cat in Category::ALL {
            assert!(!category_label(cat).is_empty());
        }
    }
}
