// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Shared data and validation for the Isolation Backend RPC contracts.
//!
//! The backend extension interface is defined by `proto/isolation_backend.proto`
//! and `proto/sandbox_protocol.proto`. [`contract`] retains validated workload
//! identities, confirmation evidence, process specifications, and local
//! byte-stream types shared by client and server. Confirmation and generation
//! checks remain mandatory before launch.

/// The agent workload to run inside the boundary.
///
/// Carried by [`contract::SandboxContext`] so a backend's `start_agent` takes no
/// spec; the bound boundary already carries what runs inside it.
#[derive(Debug, Clone)]
pub struct AgentSpec {
    /// Entrypoint program.
    pub program: String,
    /// Entrypoint arguments.
    pub args: Vec<String>,
    /// Working directory for the entrypoint, if any.
    pub workdir: Option<String>,
    /// Wall-clock timeout for the entrypoint in seconds (0 = no timeout).
    pub timeout_secs: u64,
    /// Whether the entrypoint runs interactively (inherits the parent pgrp).
    pub interactive: bool,
    /// Whether the supervisor serves the OTLP relay for this sandbox. The
    /// boundary points workload SDKs at the relay only while it is active.
    pub otlp_relay_active: bool,
}

pub mod contract;

/// Stable isolation backend name implemented by `openshell-sandbox`.
pub const BACKEND_NAME: &str = crate::isolation_registration::BUILTIN_BACKEND_NAME;

/// Resource claim set by compute drivers when the workload requests GPU access.
pub const GPU_RESOURCE_CLAIM: &str = "openshell.gpu";

/// Resource claim set when the runtime may retain supplementary groups in
/// addition to the image-derived workload identity.
pub const ALLOW_EXTRA_SUPPLEMENTARY_GROUPS_RESOURCE_CLAIM: &str =
    "openshell.identity.allow_extra_supplementary_groups";

/// Memory-backed parent used for supervisor CA material.
pub const SUPERVISOR_CA_RUNTIME_ROOT: &str = "/run/openshell-supervisor-ca";

/// Workload-visible directory for the supervisor's public HTTPS interception
/// certificate and combined trust bundle.
///
/// Keeping the material below the mount root lets runtimes that cannot assign
/// tmpfs ownership create this child as the unprivileged sandbox identity.
pub const SUPERVISOR_CA_RUNTIME_DIR: &str = "/run/openshell-supervisor-ca/material";
