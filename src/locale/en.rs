//! English locale (default, §5.14): date/place line patterns of §5.4.3
//! (`Sat, 12 Jun 2027, 14:00–18:00`, `Sat, 12 Jun 2027 (all day)`), status
//! prefixes (`❌ Cancelled`, `⏳ Postponed (was: …)`), category labels of
//! §5.9.6, the RSS title date of §5.9.5 (`12 Jun 2027 – …`) and the built-in
//! self-declaration of §5.11.1.
//!
//! Spec: §5.14, §5.4.3, §5.9.5, §5.9.6, §5.11.1

use crate::domain::category::Category;

/// Weekday abbreviations, index = `chrono::Weekday::num_days_from_monday()`
/// (0 = Monday).
///
/// Spec: §5.4.3 date/place line
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Month abbreviations, index = month − 1.
///
/// Spec: §5.4.3 date/place line
pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Suffix after a time of day: none in English.
///
/// Spec: §5.4.3 date/place line
pub const TIME_SUFFIX: &str = "";

/// "all day" marker for all-day events.
///
/// Spec: §5.4.3 date/place line
pub const ALL_DAY: &str = "all day";

/// Status prefix of a cancelled event.
///
/// Spec: §5.4.3 status prefixes
pub const CANCELLED: &str = "❌ Cancelled";

/// Status prefix of a postponed event.
///
/// Spec: §5.4.3 status prefixes
pub const POSTPONED: &str = "⏳ Postponed";

/// "was: " before the previous start time of a postponed event.
///
/// Spec: §5.4.3 status prefixes
pub const POSTPONED_WAS: &str = "was: ";

/// Category labels in the order of `Category::ALL` (§5.9.6 `en` column).
///
/// Spec: §5.9.6
pub const CATEGORY_LABELS: [&str; 13] = [
    "Sports",
    "Music",
    "Culture & theatre",
    "Fire & rescue",
    "Social & health",
    "Nature & environment",
    "Heritage & traditions",
    "Church & faith",
    "Youth & family",
    "Education & science",
    "Hobbies & leisure",
    "Politics & civic action",
    "Other",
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

/// Built-in self-declaration text (§5.11.1), used when `[legal]
/// declaration_path` has no file.
///
/// Spec: §5.11.1
pub const DECLARATION: &str = "We are a club. I am authorised to represent it online. \
     The details are correct. The club accepts the terms of use, and the contact details may be published.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_complete() {
        assert_eq!(WEEKDAYS.len(), 7);
        assert_eq!(MONTHS.len(), 12);
        assert_eq!(CATEGORY_LABELS.len(), Category::ALL.len());
        for cat in Category::ALL {
            assert!(!category_label(cat).is_empty());
        }
    }
}
