use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LessonId(pub String);

impl LessonId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestMode {
    Demo,
    Practice,
    Challenge,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reward {
    pub xp: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonDefinition {
    pub id: LessonId,
    pub title: String,
    pub prerequisites: Vec<LessonId>,
    pub reward: Reward,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CriterionSpec {
    pub id: String,
    pub title: String,
    pub points: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSnapshot {
    pub document_id: u64,
    pub revision: u64,
    pub body_text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub passed: Vec<String>,
    pub failed: Vec<String>,
    pub evidence: Vec<String>,
}

impl ValidationReport {
    pub fn score(&self, criteria: &[CriterionSpec]) -> u32 {
        criteria
            .iter()
            .filter(|criterion| self.passed.iter().any(|id| id == &criterion.id))
            .fold(0, |total, criterion| total.saturating_add(criterion.points))
    }

    pub fn is_complete(&self) -> bool {
        self.failed.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScorePolicy {
    pub pass_score: u32,
    pub perfect_score: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelRule {
    pub xp_per_level: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelProgress {
    pub level: u32,
    pub xp_in_level: u32,
    pub xp_to_next: u32,
}

impl LevelRule {
    pub fn progress(&self, total_xp: u32) -> LevelProgress {
        let xp_per_level = self.xp_per_level.max(1);
        let level = total_xp / xp_per_level + 1;
        let xp_in_level = total_xp % xp_per_level;
        LevelProgress { level, xp_in_level, xp_to_next: xp_per_level.saturating_sub(xp_in_level) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achievement {
    pub lesson_id: LessonId,
    pub score: u32,
    pub earned_xp: u32,
    pub document_id: u64,
    pub revision: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressState {
    pub total_xp: u32,
    pub achievements: BTreeMap<LessonId, Achievement>,
}

impl ProgressState {
    pub fn is_unlocked(&self, lesson: &LessonDefinition) -> bool {
        lesson.prerequisites.iter().all(|id| self.achievements.contains_key(id))
    }

    pub fn award_once(&mut self, achievement: Achievement) -> Option<u32> {
        if self.achievements.contains_key(&achievement.lesson_id) {
            return None;
        }
        let xp = achievement.earned_xp;
        self.achievements.insert(achievement.lesson_id.clone(), achievement);
        self.total_xp = self.total_xp.saturating_add(xp);
        Some(xp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prerequisites_unlock_only_after_verified_achievement() {
        let first = LessonId::new("WORD-001");
        let second = LessonId::new("WORD-002");
        let lesson = LessonDefinition { id: second, title: "Second".into(), prerequisites: vec![first.clone()], reward: Reward { xp: 10 } };
        let mut progress = ProgressState::default();
        assert!(!progress.is_unlocked(&lesson));
        progress.award_once(Achievement { lesson_id: first, score: 100, earned_xp: 10, document_id: 1, revision: 2 });
        assert!(progress.is_unlocked(&lesson));
    }

    #[test]
    fn duplicate_awards_do_not_grant_xp() {
        let id = LessonId::new("WORD-001");
        let mut progress = ProgressState::default();
        let achievement = Achievement { lesson_id: id, score: 100, earned_xp: 25, document_id: 7, revision: 9 };
        assert_eq!(progress.award_once(achievement.clone()), Some(25));
        assert_eq!(progress.award_once(achievement), None);
        assert_eq!(progress.total_xp, 25);
        assert_eq!(progress.achievements.len(), 1);
    }

    #[test]
    fn level_progress_uses_explicit_rule() {
        let progress = LevelRule { xp_per_level: 100 }.progress(250);
        assert_eq!(progress, LevelProgress { level: 3, xp_in_level: 50, xp_to_next: 50 });
    }

    #[test]
    fn validation_report_scores_only_passed_criteria() {
        let criteria =
            vec![CriterionSpec { id: "a".into(), title: "A".into(), points: 40 }, CriterionSpec { id: "b".into(), title: "B".into(), points: 60 }];
        let report = ValidationReport { passed: vec!["a".into()], failed: vec!["b".into()], evidence: vec!["criterion a passed".into()] };
        assert_eq!(report.score(&criteria), 40);
        assert!(!report.is_complete());
    }
}
