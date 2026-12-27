# Changelog

## [0.3.0]

### Added
- `LogStore::append_entries` and `CommitTracker::follow_leader`: the follower's side of AppendEntries. Before this each caller wrote it, and truncating on a late message can remove committed entries.
- A cluster simulation with lost, repeated and reordered messages and restarts.

### Fixed
- `try_advance` overflowed when `commit_index` was `u64::MAX`.

## [0.2.0]

### Fixed
- A heartbeat in the current term cleared the vote, allowing a second vote in one term.
- Votes were granted to candidates with an older log.
- Repeated ids counted as several voters.
- A very large match index made `try_advance` loop almost forever.
- `apply_entries` skipped past entries it did not have.

### Changed (breaking)
- `request_vote` takes the voter's log and the candidate's last index and term.
- `receive_vote` takes the term; `become_leader` takes the cluster size and returns `bool`.
- `append_entry` returns `None` unless leader; `effective_config` returns `None` during joint consensus.
- `enter_joint`/`complete` return `bool` and keep their order.
