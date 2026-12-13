//! The fixed category list (spec §5.9.6, to be checked with clubs – Q-07).
//!
//! A club has one category; an event inherits it unless it sets its own.
//! Output to Mobilizon uses the upper-case id [Conv: Mobilizon `categories.ex`];
//! an unknown category becomes `MEETING`.
//!
//! Spec: §5.9.6 Categories, §5.3 `actor.category` / `event.category`

/// A category from the fixed list of §5.9.6.
///
/// Spec: §5.9.6
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Sports,
    Music,
    Culture,
    FireRescue,
    Social,
    Nature,
    Heritage,
    Church,
    YouthFamily,
    Education,
    Hobby,
    Politics,
    Other,
}

impl Category {
    /// All categories in the order of the §5.9.6 table.
    ///
    /// Spec: §5.9.6
    pub const ALL: [Category; 13] = [
        Category::Sports,
        Category::Music,
        Category::Culture,
        Category::FireRescue,
        Category::Social,
        Category::Nature,
        Category::Heritage,
        Category::Church,
        Category::YouthFamily,
        Category::Education,
        Category::Hobby,
        Category::Politics,
        Category::Other,
    ];

    /// URL/API slug, e.g. `fire_rescue`.
    ///
    /// Spec: §5.9.6
    pub fn slug(self) -> &'static str {
        match self {
            Category::Sports => "sports",
            Category::Music => "music",
            Category::Culture => "culture",
            Category::FireRescue => "fire_rescue",
            Category::Social => "social",
            Category::Nature => "nature",
            Category::Heritage => "heritage",
            Category::Church => "church",
            Category::YouthFamily => "youth_family",
            Category::Education => "education",
            Category::Hobby => "hobby",
            Category::Politics => "politics",
            Category::Other => "other",
        }
    }

    /// German label for the UI and feeds.
    ///
    /// Spec: §5.9.6
    pub fn label(self) -> &'static str {
        match self {
            Category::Sports => "Sport",
            Category::Music => "Musik",
            Category::Culture => "Kultur & Theater",
            Category::FireRescue => "Feuerwehr & Rettung",
            Category::Social => "Soziales & Gesundheit",
            Category::Nature => "Natur & Umwelt",
            Category::Heritage => "Heimat & Brauchtum",
            Category::Church => "Kirche & Religion",
            Category::YouthFamily => "Jugend & Familie",
            Category::Education => "Bildung & Wissenschaft",
            Category::Hobby => "Hobby & Freizeit",
            Category::Politics => "Politik & Bürgerinitiativen",
            Category::Other => "Sonstiges",
        }
    }

    /// Mobilizon category id (upper case) [Conv: Mobilizon `categories.ex`].
    ///
    /// Spec: §5.9.6
    pub fn mobilizon_id(self) -> &'static str {
        match self {
            Category::Sports => "SPORTS",
            Category::Music => "MUSIC",
            Category::Culture => "PERFORMING_VISUAL_ARTS",
            Category::FireRescue => "COMMUNITY",
            Category::Social => "CAUSES",
            Category::Nature => "OUTDOORS_ADVENTURE",
            Category::Heritage => "LANGUAGE_CULTURE",
            Category::Church => "SPIRITUALITY_RELIGION_BELIEFS",
            Category::YouthFamily => "FAMILY_EDUCATION",
            Category::Education => "LEARNING",
            Category::Hobby => "GAMES",
            Category::Politics => "MOVEMENTS_POLITICS",
            Category::Other => "MEETING",
        }
    }

    /// Parses a slug; `None` for an unknown slug. An unknown category in a
    /// stored row becomes [`Category::Other`] (`MEETING`) on output
    /// (§5.4.3: "an unknown `category` becomes `MEETING`").
    ///
    /// Spec: §5.9.6, §5.4.3
    pub fn from_slug(slug: &str) -> Option<Category> {
        Some(match slug {
            "sports" => Category::Sports,
            "music" => Category::Music,
            "culture" => Category::Culture,
            "fire_rescue" => Category::FireRescue,
            "social" => Category::Social,
            "nature" => Category::Nature,
            "heritage" => Category::Heritage,
            "church" => Category::Church,
            "youth_family" => Category::YouthFamily,
            "education" => Category::Education,
            "hobby" => Category::Hobby,
            "politics" => Category::Politics,
            "other" => Category::Other,
            _ => return None,
        })
    }

    /// Parses a stored slug, falling back to `Other` (→ `MEETING`) for unknown
    /// values, as §5.4.3 requires for output.
    ///
    /// Spec: §5.4.3
    pub fn from_slug_or_default(slug: Option<&str>) -> Category {
        slug.and_then(Category::from_slug)
            .unwrap_or(Category::Other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_spec_5_9_6() {
        let rows = [
            ("sports", "Sport", "SPORTS"),
            ("music", "Musik", "MUSIC"),
            ("culture", "Kultur & Theater", "PERFORMING_VISUAL_ARTS"),
            ("fire_rescue", "Feuerwehr & Rettung", "COMMUNITY"),
            ("social", "Soziales & Gesundheit", "CAUSES"),
            ("nature", "Natur & Umwelt", "OUTDOORS_ADVENTURE"),
            ("heritage", "Heimat & Brauchtum", "LANGUAGE_CULTURE"),
            (
                "church",
                "Kirche & Religion",
                "SPIRITUALITY_RELIGION_BELIEFS",
            ),
            ("youth_family", "Jugend & Familie", "FAMILY_EDUCATION"),
            ("education", "Bildung & Wissenschaft", "LEARNING"),
            ("hobby", "Hobby & Freizeit", "GAMES"),
            (
                "politics",
                "Politik & Bürgerinitiativen",
                "MOVEMENTS_POLITICS",
            ),
            ("other", "Sonstiges", "MEETING"),
        ];
        assert_eq!(Category::ALL.len(), rows.len());
        for (cat, (slug, label, mz)) in Category::ALL.iter().zip(rows) {
            assert_eq!(cat.slug(), slug);
            assert_eq!(cat.label(), label);
            assert_eq!(cat.mobilizon_id(), mz);
            assert_eq!(Category::from_slug(slug), Some(*cat));
        }
        assert_eq!(Category::from_slug("bogus"), None);
        assert_eq!(
            Category::from_slug_or_default(Some("bogus")),
            Category::Other
        );
        assert_eq!(Category::from_slug_or_default(None), Category::Other);
    }
}
