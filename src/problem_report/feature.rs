// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Feature command entry routes to the authenticated Board owner.

use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::plan::authority::outcomes::{self, Machine};

/// Feature verification subcommands.
#[derive(Debug, Subcommand)]
pub enum FeatureCommand {
    /// Read the retained disposition for this WorkRequest.
    Status(FeatureArgs),
    /// Advance one original authorized decision for this WorkRequest.
    Reconcile(FeatureArgs),
}

/// Exact scoped feature lookup coordinates.
#[derive(Debug, Args)]
pub struct FeatureArgs {
    /// Registered program.
    #[arg(long)]
    program: String,
    /// Original WorkRequest identity.
    #[arg(long)]
    request: String,
}

pub(super) fn run(command: FeatureCommand, _json: bool) -> ExitCode {
    let result = match command {
        FeatureCommand::Status(args) => {
            outcomes::inspect(&args.program, Machine::Feature, &args.request)
        }
        FeatureCommand::Reconcile(args) => {
            outcomes::advance(&args.program, Machine::Feature, &args.request)
        }
    };
    match result {
        Ok(status) => {
            println!("{status}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Feature verification held ({error:?})");
            ExitCode::from(3)
        }
    }
}
