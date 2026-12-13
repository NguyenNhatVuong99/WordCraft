use serde_json::Value;
use wordcraft_engine::doc::StoryRef;
use wordcraft_engine::{CmdError, Session};

use crate::domain::DocumentSnapshot;

pub trait EngineDocumentAdapter {
    fn document_snapshot(&self) -> DocumentSnapshot;
}

pub trait EngineCommandAdapter {
    fn run_command(&mut self, id: &str, params: &Value) -> Result<Value, CmdError>;
}

impl EngineDocumentAdapter for Session {
    fn document_snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot { document_id: self.document_id(), revision: self.rev(), body_text: self.doc.plain_text(StoryRef::Body) }
    }
}

impl EngineCommandAdapter for Session {
    fn run_command(&mut self, id: &str, params: &Value) -> Result<Value, CmdError> {
        self.run(id, params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wordcraft_engine::doc::Document;

    #[test]
    fn adapter_exposes_real_document_state() {
        let mut session = Session::new(Document::from_text("Bản Word"));
        let before = session.document_snapshot();
        assert_eq!(before.body_text, "Bản Word");
        session.run_command("document.setText", &json!({"text": "Nội dung mới"})).unwrap();
        let after = session.document_snapshot();
        assert_eq!(after.body_text, "Nội dung mới");
        assert_eq!(after.document_id, before.document_id);
        assert!(after.revision >= before.revision);
    }
}
