// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit refusals where native declared-child authority requires Linux.

use ix_trace_rs::implements;
use relay_work_wire::Binding;

const UNSUPPORTED: &str = "declared child dispatch requires the matching local Linux host";

/// Native callback authority cannot be constructed on an unsupported host.
pub(crate) enum NativeChildHookCaller {}

impl NativeChildHookCaller {
    pub(crate) fn generation(&self) -> u64 {
        match *self {}
    }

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

/// Whether this host holds declared-child authority for `binding`. As on Linux, a lane running
/// on another machine has none here; a local Codex lane cannot be verified on this host.
#[implements("FR-057-AC-24", "FR-054-AC-27")]
pub(crate) fn child_dispatch_enabled(_: &str, binding: &Binding) -> Result<bool, String> {
    if binding.kind != "codex" || (!cfg!(feature = "declared-lead-policy") && is_remote(binding)) {
        return Ok(false);
    }
    Err(UNSUPPORTED.into())
}

fn is_remote(binding: &Binding) -> bool {
    relay_core::machine_name()
        .is_ok_and(|machine| !machine.as_str().eq_ignore_ascii_case(&binding.machine))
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
        if cfg!(not(feature = "declared-lead-policy")) {
            // The fixture machine is not this one, so this host holds no authority for it.
            assert_eq!(child_dispatch_enabled("EXAMPLE", &binding), Ok(false));
        }
        binding.machine = relay_core::machine_name()
            .expect("local machine name")
            .as_str()
            .to_owned();
        assert!(child_dispatch_enabled("EXAMPLE", &binding).is_err());
        assert!(child_dispatch_granted("EXAMPLE", &binding).is_err());
        assert_eq!(
            child_hook_caller("EXAMPLE", &binding).err(),
            Some(UNSUPPORTED)
        );
        binding.kind = "claude".into();
        assert_eq!(child_dispatch_enabled("EXAMPLE", &binding), Ok(false));
    }
}
