//! Shared journal lookup for legacy progression tests.

#[cfg(test)]
pub(crate) mod tests {
    use crate::data::GameData;

    pub(crate) fn recordable_milestone_ids(data: &GameData) -> std::collections::HashSet<String> {
        crate::content::authored_milestones(data, crate::content::narrative_text())
            .map(|(id, _, _)| id.to_owned())
            .collect()
    }
}
