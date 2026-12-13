use crate::domain::{LessonId, ProgressState, QuestMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestRoute {
    Empty,
    Catalogue,
    LessonDetail,
    Demo,
    Practice,
    Challenge,
    Results,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestIntent {
    OpenCatalogue,
    SelectLesson(LessonId),
    EnterMode(QuestMode),
    Back,
    Cancel,
    ShowResults,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestController {
    pub route: QuestRoute,
    pub selected_lesson: Option<LessonId>,
    pub active_attempt: Option<(LessonId, QuestMode)>,
    pub progress: ProgressState,
}

impl Default for QuestController {
    fn default() -> Self {
        Self { route: QuestRoute::Empty, selected_lesson: None, active_attempt: None, progress: ProgressState::default() }
    }
}

impl QuestController {
    pub fn apply(&mut self, intent: QuestIntent) {
        match intent {
            QuestIntent::OpenCatalogue => {
                self.route = QuestRoute::Catalogue;
                self.active_attempt = None;
            }
            QuestIntent::SelectLesson(id) => {
                self.selected_lesson = Some(id);
                self.route = QuestRoute::LessonDetail;
                self.active_attempt = None;
            }
            QuestIntent::EnterMode(mode) => {
                if let Some(id) = self.selected_lesson.clone() {
                    self.active_attempt = Some((id, mode));
                    self.route = match mode {
                        QuestMode::Demo => QuestRoute::Demo,
                        QuestMode::Practice => QuestRoute::Practice,
                        QuestMode::Challenge => QuestRoute::Challenge,
                    };
                }
            }
            QuestIntent::Back => match self.route {
                QuestRoute::Demo | QuestRoute::Practice | QuestRoute::Challenge | QuestRoute::Results => {
                    self.route = QuestRoute::LessonDetail;
                    self.active_attempt = None;
                }
                QuestRoute::LessonDetail => self.route = QuestRoute::Catalogue,
                QuestRoute::Catalogue | QuestRoute::Empty => self.route = QuestRoute::Empty,
            },
            QuestIntent::Cancel => {
                self.route = QuestRoute::LessonDetail;
                self.active_attempt = None;
            }
            QuestIntent::ShowResults => self.route = QuestRoute::Results,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_lesson_and_active_attempt_are_distinct() {
        let id = LessonId::new("WORD-001");
        let mut controller = QuestController::default();
        controller.apply(QuestIntent::OpenCatalogue);
        controller.apply(QuestIntent::SelectLesson(id.clone()));
        assert_eq!(controller.selected_lesson, Some(id.clone()));
        assert_eq!(controller.active_attempt, None);
        controller.apply(QuestIntent::EnterMode(QuestMode::Practice));
        assert_eq!(controller.active_attempt, Some((id, QuestMode::Practice)));
        assert_eq!(controller.route, QuestRoute::Practice);
    }

    #[test]
    fn back_and_cancel_leave_selected_lesson_usable() {
        let mut controller = QuestController::default();
        controller.apply(QuestIntent::SelectLesson(LessonId::new("WORD-001")));
        controller.apply(QuestIntent::EnterMode(QuestMode::Challenge));
        controller.apply(QuestIntent::Cancel);
        assert_eq!(controller.route, QuestRoute::LessonDetail);
        assert_eq!(controller.active_attempt, None);
        assert!(controller.selected_lesson.is_some());
    }
}
