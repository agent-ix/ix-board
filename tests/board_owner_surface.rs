use ix_board::{MemoryStore, ProgramStore, plan::assign};
use ix_factory_contracts::{
    event::AssignmentCaseBindingReadbackV2,
    identity::{QualifiedRef, SubjectRevision},
};
use ix_trace_rs::trace;

#[test]
#[trace("FR-1572-AC-2")]
fn dependent_crate_can_supply_the_real_board_store_to_the_m12_reader() {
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
    let _store: &mut dyn ProgramStore = &mut store;
    let _reader: fn(
        &mut dyn ProgramStore,
        &ix_board::program_registry::ProgramDefinition,
        QualifiedRef,
        SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, ix_board::plan::PlanError> =
        assign::case_binding_readback_v2;
    assert_eq!(program.name(), "QSL");
}
