//! # consensus-raft
//!
//! A Raft consensus protocol simulation implementing leader election,
//! log replication, commitment, and membership changes.
//!
//! ## Modules
//! - `election` — Leader election with timeout-based voting
//! - `log` — Replicated log entries and consistency checking
//! - `commit` — Log commitment and advancement
//! - `membership` — Cluster membership changes (C_old/C_new)
//! - `state` — Node state management (follower, candidate, leader)

pub mod commit;
pub mod election;
pub mod log;
pub mod membership;
pub mod state;

pub use commit::{advance_commit_index, CommitTracker};
pub use election::{request_vote, start_election, ElectionState, NodeRole};
pub use log::{LogEntry, LogIndex, LogStore, LogTerm};
pub use membership::{JointConsensus, MembershipConfig};
pub use state::{NodeId, RaftNode, Term};
