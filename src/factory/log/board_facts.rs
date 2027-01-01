// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Exact M55 Stage A receipt for a protected local Board original.

use ix_factory_contracts::scope::OriginalEvidence;
use serde::{Deserialize, Serialize};

use crate::plan::authority::{Hold, Original};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppendReceipt {
    fact: OriginalEvidence,
    sequence: u64,
    model_revision: String,
    prepared: Original,
}

pub(crate) fn receipt(
    fact: &OriginalEvidence,
    sequence: u64,
    model_revision: &str,
    prepared: &Original,
) -> Result<AppendReceipt, Hold> {
    sequence.checked_add(1).ok_or(Hold::Stale)?;
    Ok(AppendReceipt {
        fact: fact.clone(),
        sequence,
        model_revision: model_revision.into(),
        prepared: prepared.clone(),
    })
}

impl AppendReceipt {
    pub(crate) fn compare(
        &self,
        fact: &OriginalEvidence,
        model_revision: &str,
    ) -> Result<(), Hold> {
        if &self.fact != fact || self.model_revision != model_revision {
            return Err(Hold::Unverified("E240 original fact and model"));
        }
        Ok(())
    }
}
