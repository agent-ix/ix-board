// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit refusals where native declared-child authority requires Linux.

use ix_trace_rs::implements;
use relay_work_wire::Binding;

const UNSUPPORTED: &str = "declared child dispatch requires the matching local Linux host";

pub(crate) struct NativeChildHookCaller {
    _private: (),
}

impl NativeChildHookCaller {
    #[implements("FR-057-AC-24")]
    pub(crate) fn check_current(&self) -> Result<(), &'static str> {
        Err(UNSUPPORTED)
    }
}

#[implements("FR-057-AC-24")]
pub(crate) fn child_hook_caller(
    _: &str,
    _: &Binding,
) -> Result<NativeChildHookCaller, &'static str> {
    Err(UNSUPPORTED)
}

#[implements("FR-057-AC-24")]
pub(crate) fn child_dispatch_granted(_: &str, _: &Binding) -> Result<(), String> {
    Err(UNSUPPORTED.into())
}

#[implements("FR-057-AC-24")]
pub(crate) fn child_dispatch_enabled(_: &str, binding: &Binding) -> Result<bool, String> {
    if binding.kind != "codex" {
        return Ok(false);
    }
    Err(UNSUPPORTED.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-24")]
    fn unsupported_host_never_grants_native_child_authority() {
        let mut binding = Binding {
            machine: "fixture".into(),
            pane: "w1:p1".into(),
            session: "thread".into(),
            process_id: 123,
            kind: "codex".into(),
            address: "fixture:dev:lead".into(),
        };
        assert!(child_dispatch_enabled("EXAMPLE", &binding).is_err());
        assert!(child_dispatch_granted("EXAMPLE", &binding).is_err());
        assert!(child_hook_caller("EXAMPLE", &binding).is_err());
        assert_eq!(
            NativeChildHookCaller { _private: () }.check_current(),
            Err(UNSUPPORTED)
        );
        binding.kind = "claude".into();
        assert_eq!(child_dispatch_enabled("EXAMPLE", &binding), Ok(false));
    }
}
