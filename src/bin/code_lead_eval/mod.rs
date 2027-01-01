// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

pub(super) mod c1;
pub(super) mod c2;
pub(super) mod c3;
pub(super) mod c5;
pub(super) mod c6_inventory;
mod fake_services;
pub(super) mod fixture_setup;
pub(super) mod lifecycle;
pub(super) mod lifecycle_cli;
pub(super) mod live;
pub(super) mod live_b4;
pub(super) mod live_capture;
pub(super) mod live_history;
pub(super) mod live_lane;
pub(super) mod live_lifecycle;
pub(super) mod live_table;
pub(super) mod live_wait;
pub(super) mod scope;
pub(super) mod stop;
pub(super) mod stop_cli;
fn approved_d2_blocker(ticket: &str, owner_id: &str, owner_name: &str) -> bool {
    ticket == "SWM-1500"
        && owner_id == "4ba79bb5-9c97-4517-8efe-762d20d34d0d"
        && owner_name == "Peter Krenesky"
}
