# consensus-raft

Building blocks of the Raft consensus protocol: voting, a replicated log, commit tracking and membership changes.

There is no network, no timer and no storage. You deliver the messages, decide when an election starts, and persist the term, vote and log before replying. It is for learning and simulation, not a complete Raft.

## Features

- **Leader Election** — Terms, one vote per term, up-to-date log check
- **Log Replication** — In-memory log store with consistency checking and truncation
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
use consensus_raft::election::start_election;

let mut node = RaftNode::new(1, 150);
start_election(&mut node.election);
let term = node.current_term();
node.election.receive_vote(2, term);
assert!(node.election.become_leader(3));
assert_eq!(node.append_entry(vec![42]), Some(1));
```

## Testing

```bash
cargo test
cargo clippy
```

## License

MIT
