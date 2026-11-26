//! Journal and town-voice checks: that the flat milestone id space has no
//! collisions, that every recorded moment is remarked on by somebody, and that
//! no authored line waits on a beat the game never records.
//!
//! Split out of `game_data_progression_tests.rs` at 692 lines. The playability
//! checks there ask whether the game can be finished; these ask whether it says
//! anything about it. `recordable_milestone_ids` lives here because it is a
//! statement about the journal id space rather than about progression.

#[cfg(test)]
pub(crate) mod tests {
    use crate::data::load_embedded;
    use crate::data::GameData;

    pub(crate) fn recordable_milestone_ids(data: &GameData) -> std::collections::HashSet<String> {
        crate::content::authored_milestones(data, crate::content::narrative_text())
            .map(|(id, _, _)| id.to_owned())
            .collect()
    }

    #[test]
    fn every_recorded_moment_gets_remarked_on_by_somebody() {
        use crate::content::narrative_text;

        let data = load_embedded().expect("embedded game data should load");
        let narrative = narrative_text();

        assert!(
            !narrative.reactions.is_empty(),
            "no reactions loaded at all — the split reactions files are not reaching the game"
        );

        // Reactions are one file per speaker, so a table entry left out of
        // `REACTION_SOURCES` does not fail to compile — it just makes that
        // townsperson mute. Forgetting exactly this kind of registration has
        // broken four tests at once before; here it would break none.
        let mute = data
            .npcs
            .iter()
            .filter(|npc| {
                !narrative
                    .reactions
                    .iter()
                    .any(|reaction| reaction.npc_id == npc.id)
            })
            .map(|npc| npc.id.clone())
            .collect::<Vec<_>>();
        assert!(
            mute.is_empty(),
            "townsfolk with no reactions loaded — a speaker file is likely unregistered: {mute:?}"
        );

        let spoken_for = narrative
            .reactions
            .iter()
            .map(|reaction| reaction.after_milestone.clone())
            .collect::<std::collections::HashSet<_>>();

        // `entry_lab_recovered` is handed out by `initial_journal_milestones`
        // before the player has done anything, so it is the game's starting
        // condition rather than a moment: a reaction on it would fire in the
        // very first conversation, which is what `phase1_dialogue.intro` is
        // for. Everything else here is earned.
        const RECORDED_AT_NEW_GAME: [&str; 1] = ["entry_lab_recovered"];

        // Quest beats and the fixed narrative spine both. The check used to
        // cover quests alone, and the consequence was exactly what you would
        // expect: every pass wired its *new* content into the reactions list
        // while the spine went unremarked. `containment_started` and
        // `observatory_ending` had nobody at all — the second of those being
        // the last beat in the game. An ending nine townsfolk have no opinion
        // about does not read as finished; it reads as stopped.
        let silent = data
            .quests
            .iter()
            .flat_map(|quest| quest.completion_milestones.iter())
            .map(|milestone| milestone.id.clone())
            .chain(
                narrative
                    .milestones
                    .all()
                    .into_iter()
                    .map(|milestone| milestone.id.clone()),
            )
            // And discoveries. Recipes became a third writer into the journal
            // and this check was never taught about them, so a formula the
            // player worked out for themselves landed with nobody saying a word.
            .chain(
                data.recipes
                    .iter()
                    .flat_map(|recipe| recipe.discovery_milestones.iter())
                    .map(|milestone| milestone.id.clone()),
            )
            // And treated things, which are the *fourth* writer into the
            // journal. `recordable_milestone_ids` has known that since the
            // apply-potion verb shipped and this check never did — so the whole
            // class went unremarked, and three new targets could be authored
            // with the suite green and nobody in the valley saying a word.
            .chain(
                data.areas
                    .iter()
                    .flat_map(|area| area.apply_targets.iter())
                    .flat_map(|target| target.completion_milestones.iter())
                    .map(|milestone| milestone.id.clone()),
            )
            .filter(|id| !RECORDED_AT_NEW_GAME.contains(&id.as_str()))
            .filter(|id| !spoken_for.contains(id))
            .collect::<std::collections::BTreeSet<_>>();

        assert!(
            silent.is_empty(),
            "moments the journal records that nobody in town says a word about: {silent:?}"
        );
    }

    /// The story bible is a lock on a history the content already commits to,
    /// which only helps if it keeps up with the content. Prose is too brittle
    /// to assert on, but ids are not: every townsperson who carries an arc, and
    /// every beat on the narrative spine, has to be named somewhere in it.
    ///
    /// This catches the failure that makes a bible worse than useless — a new
    /// townsperson or a new spine beat landing while the document still
    /// describes the old shape, so the next writer trusts something stale.
    #[test]
    fn the_story_bible_still_describes_the_game_that_exists() {
        use crate::content::narrative_text;

        let bible = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/story_bible.md"),
        )
        .expect("docs/story_bible.md should exist");

        let data = load_embedded().expect("embedded game data should load");
        let mut missing = Vec::new();

        for npc in &data.npcs {
            if npc.quest_chain().is_empty() {
                continue;
            }
            // Named by first name, which is how the document reads.
            if !bible.contains(&npc.name) {
                missing.push(format!("townsperson {} ({})", npc.name, npc.id));
            }
        }
        for milestone in narrative_text().milestones.all() {
            if !bible.contains(&milestone.id) {
                missing.push(format!("spine beat {}", milestone.id));
            }
        }

        missing.sort();
        assert!(
            missing.is_empty(),
            "the story bible does not mention:
{missing:#?}"
        );
    }
}
