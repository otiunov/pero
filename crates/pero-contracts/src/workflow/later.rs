//! The fields of later waves. The first version rejects them as unknown fields; this table
//! lets a message name the feature a rejected field belongs to.

/// Where in a workflow file a later-wave field belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaterPlace {
    /// The top level of the file.
    Workflow,
    /// The `schedule` block.
    Schedule,
    /// A step.
    Step,
    /// The `notify` block.
    Notify,
}

/// A field of a later wave, which the first version rejects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaterField {
    /// Where the field belongs.
    pub place: LaterPlace,
    /// The name of the field.
    pub name: &'static str,
    /// The feature the field belongs to, worded to fit after “belongs to”.
    pub feature: &'static str,
}

const fn later(place: LaterPlace, name: &'static str, feature: &'static str) -> LaterField {
    LaterField {
        place,
        name,
        feature,
    }
}

/// The later-wave fields. Reading does not consult the table: it is data for messages.
pub const LATER_FIELDS: &[LaterField] = &[
    later(
        LaterPlace::Workflow,
        "run_after",
        "running after another workflow",
    ),
    later(LaterPlace::Schedule, "catchup", "catch-up"),
    later(LaterPlace::Schedule, "max_catchup", "catch-up"),
    later(LaterPlace::Step, "when", "branching"),
    later(LaterPlace::Step, "trigger", "branching"),
    later(LaterPlace::Step, "start", "start and poll steps"),
    later(LaterPlace::Step, "poll", "start and poll steps"),
    later(LaterPlace::Step, "image", "containers"),
    later(LaterPlace::Step, "compose", "containers"),
    later(LaterPlace::Notify, "stalled", "the stalled notification"),
];

/// The later-wave field with this name, if there is one. The comparison is exact.
pub fn later_field(name: &str) -> Option<&'static LaterField> {
    LATER_FIELDS.iter().find(|field| field.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_ten_fields_with_different_names() {
        assert_eq!(LATER_FIELDS.len(), 10);
        for (index, field) in LATER_FIELDS.iter().enumerate() {
            assert_eq!(later_field(field.name), Some(field));
            assert!(!field.feature.is_empty());
            assert!(
                LATER_FIELDS
                    .iter()
                    .skip(index + 1)
                    .all(|other| other.name != field.name)
            );
        }
    }

    #[test]
    fn the_lookup_is_exact() {
        let when = later_field("when").unwrap();
        assert_eq!(when.place, LaterPlace::Step);
        assert_eq!(when.feature, "branching");
        for name in ["", "When", " when", "when ", "format", "steps", "grace"] {
            assert_eq!(later_field(name), None, "{name:?}");
        }
    }
}
