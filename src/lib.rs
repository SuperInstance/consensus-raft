//! # consensus-raft
//!
//! Building blocks of the Raft protocol: voting, a replicated log, commit
//! tracking and joint consensus. There is no network, timer or storage; you
//! drive the state and persist it yourself.
//!
//! ## Modules
//! - `election` — Voting and terms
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
