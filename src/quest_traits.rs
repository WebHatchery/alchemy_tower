//! Shared matching rules for authored request traits.

pub(crate) fn required_traits<'a>(legacy_trait: &'a str, traits: &'a [String]) -> Vec<&'a str> {
    let mut required = traits.iter().map(String::as_str).collect::<Vec<_>>();
    if !legacy_trait.is_empty() && !required.contains(&legacy_trait) {
        required.push(legacy_trait);
    }
    required
}

/// Check a request's trait threshold against supplied traits.
/// A zero minimum requires all authored traits. The legacy trait joins the list
/// if it is present and has not already been listed.
pub fn matches_trait_requirements(
    legacy_trait: &str,
    traits: &[String],
    minimum_matches: u32,
    actual_traits: &[String],
) -> bool {
    let required = required_traits(legacy_trait, traits);
    matching_requirement_count(&required, actual_traits)
        >= requirement_target(required.len(), minimum_matches)
}

pub(crate) fn requirement_target(requirement_count: usize, configured_minimum: u32) -> usize {
    if requirement_count == 0 {
        return 0;
    }
    if configured_minimum == 0 {
        return requirement_count;
    }
    (configured_minimum as usize).min(requirement_count)
}

pub(crate) fn matching_requirement_count(required: &[&str], actual: &[String]) -> usize {
    required
        .iter()
        .filter(|required_value| {
            actual
                .iter()
                .any(|actual_value| actual_value == *required_value)
        })
        .count()
}
