// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

#![forbid(unsafe_code)]

//! Shared data and validation for the Isolation Backend RPC contracts.
//!
//! The backend extension interface is defined by `proto/isolation_backend.proto`
//! and `proto/sandbox_protocol.proto`. The supervisor uses the concrete RPC
//! client in `openshell-sandbox-backend`; backends implement the generated
//! services without implementing a parallel Rust backend trait.
//!
//! The definitions live in `openshell-driver-sdk`; this crate re-exports them.
//!
//! [`contract`] retains validated workload identities, confirmation evidence,
//! process specifications, and local byte-stream types shared by client and
//! server. Confirmation and generation checks remain mandatory before launch.

pub use openshell_driver_sdk::isolation_interface::*;
