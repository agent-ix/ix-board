// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Store the whole record before publishing its identity. Retry repairs a missed
//! relay append, and the same id can never overwrite an earlier range.

use std::path::Path;

use ix_trace_rs::implements;

use super::Issued;
use super::archive_store::{self, Entry};
use crate::factory::error::{FactoryError, FactoryErrorCode};
use crate::factory::event::{EventId, ForecastIssued, NewEvent, Payload};
use crate::factory::log::{FactoryLog, candidate};
use crate::factory::model::{Subject, Timestamp};

#[implements("FR-091-AC-8", "FR-091-AC-13")]
pub(in crate::factory) fn issue(
    log: &mut FactoryLog<'_>,
    path: &Path,
    record: &Issued,
    now: Timestamp,
) -> Result<(), FactoryError> {
    if record.scenario.is_some() {
        return Err(FactoryError::new(
            FactoryErrorCode::Payload,
            "capacity scenarios are previews",
        ));
    }
    let issued = ForecastIssued {
        items: record.items.keys().cloned().collect(),
    };
    let payload = match record.format.as_str() {
        super::FORMAT => Payload::FactoryForecastIssued(issued),
        super::OPERATIONS_FORMAT => Payload::FactoryOperationForecastIssued(issued),
        _ => {
            return Err(FactoryError::new(
                FactoryErrorCode::Format,
                "unknown issued forecast format",
            ));
        }
    };
    let fact = NewEvent {
        id: EventId::forecast_issued(&record.id)?,
        host: None,
        subject: Subject::Forecast(record.id.clone()),
        related: Vec::new(),
        event_time: Some(record.as_of),
        time_quality: crate::factory::model::TimeQuality::Exact,
        payload,
    };
    candidate(&fact, now)?;
    save(path, record)?;
    let result = log.append(vec![fact], now)?;
    if let Some(refused) = result.refused.first() {
        return Err(FactoryError::new(refused.error, &refused.message));
    }
    if !result.conflicts.is_empty() {
        return Err(FactoryError::new(
            FactoryErrorCode::Conflict,
            format!("forecast {} conflicts with its log entry", record.id),
        ));
    }
    Ok(())
}

fn save(path: &Path, record: &Issued) -> Result<(), FactoryError> {
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| FactoryError::store(e.to_string()))?;
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)
        .map_err(|e| FactoryError::store(e.to_string()))?;
    file.lock()
        .map_err(|e| FactoryError::store(e.to_string()))?;
    let entries = archive_store::read(path).map_err(|e| FactoryError::store(e.to_string()))?;
    for entry in entries {
        if let Entry::Issued { forecast } = entry
            && record.id == forecast.id
        {
            if record != forecast.as_ref() {
                return Err(FactoryError::new(
                    FactoryErrorCode::Conflict,
                    format!("different history for {}", record.id),
                ));
            }
            return Ok(());
        }
    }
    archive_store::append(
        path,
        &[Entry::Issued {
            forecast: Box::new(record.clone()),
        }],
    )
    .map_err(|e| FactoryError::store(e.to_string()))?;
    file.sync_data()
        .map_err(|e| FactoryError::store(e.to_string()))
}
