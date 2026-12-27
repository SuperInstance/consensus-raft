# consensus-raft

Building blocks of the Raft consensus protocol: voting, a replicated log, commit tracking and membership changes.

There is no network, no timer and no storage. You deliver the messages, decide when an election starts, and persist the term, vote and log before replying. It is for learning and simulation, not a complete Raft.

Some rules of the paper's Figure 2 stay with you:

- A reply carrying a higher term: call `step_down`.
- After winning an election, reset your `nextIndex` and `matchIndex` for every server. Do not reuse the old ones.
- Count votes and match indices from each member once. `try_advance` sees numbers, not names.
- `become_leader` and `try_advance` count one configuration. During joint consensus, check votes with `JointConsensus::has_quorum` instead.

## Features

- **Leader Election** — Terms, one vote per term, up-to-date log check
- **Log Replication** — The follower's side of AppendEntries, safe against late and repeated messages
- **Commit Tracking** — Commit index advancement on a majority, current term only
- **Membership Changes** — Joint consensus (C_old/C_new) majorities
- **Node State** — A node's election, log and commit state together

## Modules

| Module | Description |
|--------|-------------|
| `election` | Voting and terms |
| `log` | Replicated log entries and consistency checking |
| `commit` | Log commitment and advancement |
| `membership` | Cluster membership changes (C_old/C_new) |
| `state` | Node state management (follower, candidate, leader) |

## Usage

```rust
use consensus_raft::state::RaftNode;
use consensus_raft::election::{receive_heartbeat, start_election};

let mut node = RaftNode::new(1, 150);
start_election(&mut node.election);
let term = node.current_term();
node.election.receive_vote(2, term);
assert!(node.election.become_leader(3));
assert_eq!(node.append_entry(vec![42]), Some(1));

// A follower takes the entry and the leader's commit index.
let mut follower = RaftNode::new(2, 150);
assert!(receive_heartbeat(&mut follower.election, 1, term));
let entries = node.log.get_range(1, 1);
let last = follower.log.append_entries(0, 0, &entries).unwrap();
follower.commit.follow_leader(1, last);
assert_eq!(follower.commit.apply_entries(&follower.log), vec![vec![42]]);
```

## Testing

```bash
cargo test
cargo clippy
```

## Installation

```toml
[dependencies]
consensus-raft = "0.3"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/consensus-raft
- crates.io: https://crates.io/crates/consensus-raft

## License

MIT
