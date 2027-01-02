use ix_board::{MemoryStore, ProgramStore, plan::assign};
use ix_factory_contracts::{
    event::AssignmentCaseBindingReadbackV2,
    identity::{QualifiedRef, SubjectRevision},
};
use ix_trace_rs::trace;

#[test]
#[trace("FR-1572-AC-2")]
fn dependent_crate_calls_the_authenticated_m12_reader_with_its_board_store() {
    let mut store = MemoryStore::default();
    store
        .put(
            "QSL",
            None,
            &serde_json::json!({
                "version": ix_board::program_review::PROGRAM_SCHEMA_VERSION,
                "program": "QSL",
            }),
            "test",
        )
        .unwrap();
    let program = ix_board::program_registry::fetch(&mut store, "QSL").unwrap();
    let assignment = QualifiedRef {
        kind: "assignment".into(),
        issuer: "Board".into(),
        issued_id: "absent-m12-original".into(),
    };
    let case = SubjectRevision {
        subject: QualifiedRef {
            kind: "case".into(),
            issuer: "Board".into(),
            issued_id: "absent-case".into(),
        },
        revision: "1".into(),
    };
    let _store: &mut dyn ProgramStore = &mut store;
    let _reader: fn(
        &mut dyn ProgramStore,
        &ix_board::program_registry::ProgramDefinition,
        QualifiedRef,
        SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, ix_board::plan::PlanError> =
        assign::case_binding_readback_v2;

    let refusal = assign::case_binding_readback_v2(&mut store, &program, assignment, case)
        .expect_err("an unplaced integration test caller must not read M12 owner records");
    assert!(refusal.to_string().contains("M12 owner read refused"));
}
