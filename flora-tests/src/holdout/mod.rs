//! Independent holdout suite for the WS8 IAM/multi-tenancy contracts.
//!
//! These tests are derived from the portfolio contracts (Zitadel/IAM decision
//! `zitadel-iam`: cross-tenant isolation, RLS defense in depth, RP lifecycle
//! hardening, and membership authority), never from the implementation under
//! test. Tests that encode a contract not yet implemented are marked
//! `#[ignore = "holdout: ..."]`; run them with:
//!
//! ```text
//! cargo test -p flora-tests holdout -- --ignored --test-threads=1
//! ```
//!
//! DB-backed holdouts need `FLORA_DATABASE__POSTGRES_URL` (or `DATABASE_URL`)
//! pointing at PostgreSQL 18.

mod auth;
mod membership;
mod oidc;
mod rls;
mod support;
mod tenant;
