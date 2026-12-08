// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Control server and authenticated long-lived headless daemon (AF9).
//!
//! The binary entry point lives in `main.rs`; the router, UDS server,
//! authentication, budget, session isolation, and audit modules are
//! exposed here so integration tests and embedders can mount them directly.

pub mod api;
pub mod audit;
pub mod auth;
pub mod budget;
pub mod guard;
pub mod handlers;
pub mod project;
pub mod provenance;
pub mod runner;
pub mod server;
pub mod session;
pub mod sso;
#[cfg(unix)]
pub mod uds;
#[cfg(not(unix))]
pub mod uds {
    //! Non-Unix stub (XP3): the UDS JSONL transport has no Windows named-pipe
    //! implementation yet. Construction compiles; binding fails with a typed
    //! unsupported error. The HTTP/WebSocket daemon APIs are unaffected.
    use std::path::PathBuf;
    use std::sync::Arc;

    use saturn_commands::context::AppContext;

    use crate::audit::SharedAuditLogger;
    use crate::auth::AuthManager;
    use crate::session::SessionManager;

    pub struct UdsServer {
        socket_path: PathBuf,
        #[allow(dead_code)]
        auth: Arc<AuthManager>,
        #[allow(dead_code)]
        sessions: Arc<SessionManager>,
        #[allow(dead_code)]
        audit: SharedAuditLogger,
        #[allow(dead_code)]
        app: Arc<AppContext>,
        #[allow(dead_code)]
        project_root: Option<PathBuf>,
    }

    impl UdsServer {
        pub fn new(
            socket_path: impl Into<PathBuf>,
            auth: Arc<AuthManager>,
            sessions: Arc<SessionManager>,
            audit: SharedAuditLogger,
            app: Arc<AppContext>,
            project_root: Option<PathBuf>,
        ) -> Self {
            Self {
                socket_path: socket_path.into(),
                auth,
                sessions,
                audit,
                app,
                project_root,
            }
        }

        pub async fn bind(&self) -> std::io::Result<std::convert::Infallible> {
            Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                format!(
                    "UDS transport is unavailable on this OS (XP3 port pending): {}",
                    self.socket_path.display()
                ),
            ))
        }

        pub async fn run(&self, _listener: std::convert::Infallible) {}
    }
}

pub use audit::{AuditLogger, AuditRecord, compute_argument_hash};
pub use auth::{AuthClaims, AuthError, AuthManager, Role};
pub use budget::{BudgetError, RateLimiter, TimeBudget};
pub use project::{ProjectError, project_close, project_open, project_save, project_status};
pub use provenance::{ProvenanceError, validate_path_containment, validate_untrusted_media_text};
pub use runner::{
    ByoEndpoint, EndpointError, JobRecord, JobState, RunnerConfig, RunnerError, RunnerService,
    RunnerStatus, WorkerBudget, WorkerError, WorkerLease, WorkerUsage,
};
pub use server::{ControlServer, DaemonConfig};
pub use session::{DaemonSession, SessionError, SessionManager};
pub use sso::{SsoAuthSuccess, SsoConfig, SsoError, SsoManager};
pub use uds::UdsServer;
