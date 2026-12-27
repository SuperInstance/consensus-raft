//! A small cluster over a network that loses, repeats and reorders messages,
//! with restarts. The safety properties of the Raft paper (Figure 3) are checked
//! against a plain record kept outside the nodes.

use consensus_raft::election::*;
use consensus_raft::log::{LogEntry, LogStore};
use consensus_raft::{CommitTracker, NodeRole, RaftNode};
use std::collections::HashMap;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[derive(Clone)]
enum Msg {
    Ask {
        term: u64,
        last: u64,
        last_term: u64,
    },
    Vote {
        term: u64,
    },
    Append {
        term: u64,
        prev: u64,
        prev_term: u64,
        entries: Vec<LogEntry>,
        commit: u64,
    },
    Appended {
        term: u64,
        ok: Option<u64>,
    },
}

#[derive(Default)]
struct Seen {
    leaders: HashMap<u64, usize>,
    committed: Vec<LogEntry>,
}

impl Seen {
    fn check(&mut self, node: &RaftNode) {
        for i in 1..=node.commit.commit_index {
            let e = node.log.get(i).expect("committed entry is in the log");
            match self.committed.get(i as usize - 1) {
                Some(first) => assert_eq!(first, e, "index {i} committed twice"),
                None => self.committed.push(e.clone()),
            }
        }
    }
}

fn run(seed: u64, seen: &mut Seen) {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let n = 3 + r.below(3) as usize;
    let mut nodes: Vec<_> = (0..n as u64).map(|i| RaftNode::new(i, 150)).collect();
    let mut next = vec![vec![1u64; n]; n];
    let mut matched = vec![vec![0u64; n]; n];
    let mut net: Vec<(usize, usize, Msg)> = Vec::new();

    for step in 0..1500u64 {
        let a = r.below(n as u64) as usize;
        match r.below(100) {
            0..=2 => {
                let term = start_election(&mut nodes[a].election);
                let (last, last_term) = (nodes[a].log.last_index(), nodes[a].log.last_term());
                for b in (0..n).filter(|&b| b != a) {
                    net.push((
                        a,
                        b,
                        Msg::Ask {
                            term,
                            last,
                            last_term,
                        },
                    ));
                }
            }
            3..=12 => {
                nodes[a].append_entry(step.to_le_bytes().to_vec());
            }
            13..=30 if nodes[a].is_leader() => {
                for b in (0..n).filter(|&b| b != a) {
                    let prev = next[a][b] - 1;
                    let node = &nodes[a];
                    let end = prev + 1 + r.below(4);
                    net.push((
                        a,
                        b,
                        Msg::Append {
                            term: node.current_term(),
                            prev,
                            prev_term: node.log.get(prev).map_or(0, |e| e.term),
                            entries: node.log.get_range(prev + 1, end),
                            commit: node.commit.commit_index,
                        },
                    ));
                }
            }
            31 => {
                // Restart: term, vote and log survive; the rest does not.
                let old = &nodes[a];
                let mut new = RaftNode::new(a as u64, 150);
                new.election.current_term = old.election.current_term;
                new.election.voted_for = old.election.voted_for;
                new.log = old.log.clone();
                new.commit = CommitTracker::new();
                nodes[a] = new;
            }
            _ if !net.is_empty() => {
                let i = r.below(net.len() as u64) as usize;
                // Delivered and kept, delivered once, or lost.
                let fate = r.below(10);
                let (from, to, msg) = if fate == 0 {
                    net[i].clone()
                } else {
                    net.swap_remove(i)
                };
                if fate == 1 {
                    continue;
                }
                let node = &mut nodes[to];
                match msg {
                    Msg::Ask {
                        term,
                        last,
                        last_term,
                    } => {
                        if request_vote(
                            &mut node.election,
                            &node.log,
                            from as u64,
                            term,
                            last,
                            last_term,
                        ) {
                            net.push((to, from, Msg::Vote { term }));
                        }
                    }
                    Msg::Vote { term } => {
                        node.election.receive_vote(from as u64, term);
                        if node.election.become_leader(n) {
                            next[to] = vec![node.log.last_index() + 1; n];
                            matched[to] = vec![0; n];
                            let first = *seen.leaders.entry(term).or_insert(to);
                            assert_eq!(first, to, "two leaders in term {term}");
                            for (i, e) in seen.committed.iter().enumerate() {
                                assert_eq!(
                                    node.log.get(i as u64 + 1),
                                    Some(e),
                                    "leader lacks a committed entry"
                                );
                            }
                        }
                    }
                    Msg::Append {
                        term,
                        prev,
                        prev_term,
                        entries,
                        commit,
                    } => {
                        let mut ok = None;
                        if receive_heartbeat(&mut node.election, from as u64, term) {
                            ok = node.log.append_entries(prev, prev_term, &entries);
                            if let Some(last) = ok {
                                node.commit.follow_leader(commit, last);
                            }
                        }
                        let term = node.current_term();
                        net.push((to, from, Msg::Appended { term, ok }));
                    }
                    Msg::Appended { term, ok } => {
                        if term > node.current_term() {
                            node.election.step_down(term, None);
                        } else if term == node.current_term()
                            && node.election.role == NodeRole::Leader
                        {
                            match ok {
                                Some(last) => {
                                    matched[to][from] = matched[to][from].max(last);
                                    next[to][from] = matched[to][from] + 1;
                                }
                                None => next[to][from] = next[to][from].saturating_sub(1).max(1),
                            }
                            matched[to][to] = node.log.last_index();
                            node.commit.try_advance(&matched[to], n, term, &node.log);
                        }
                    }
                }
            }
            _ => {}
        }
        for node in &nodes {
            seen.check(node);
        }
    }
    // Log Matching: the same index and term means the same prefix.
    for x in &nodes {
        for y in &nodes {
            let upto = x.log.last_index().min(y.log.last_index());
            if let Some(i) = (1..=upto)
                .rev()
                .find(|&i| x.log.get(i).map(|e| e.term) == y.log.get(i).map(|e| e.term))
            {
                assert_eq!(x.log.get_range(1, i), y.log.get_range(1, i));
            }
        }
    }
}

#[test]
fn committed_entries_survive_a_bad_network() {
    let mut total = 0;
    for seed in 0..1500 {
        let mut seen = Seen::default();
        run(seed, &mut seen);
        total += seen.committed.len();
    }
    assert!(total > 3000, "only {total} entries committed");
}

#[test]
fn append_entries_follows_figure_2() {
    let e = |index, term| LogEntry {
        index,
        term,
        command: vec![],
    };
    let mut log = LogStore::new();
    assert_eq!(
        log.append_entries(0, 0, &[e(1, 1), e(2, 1), e(3, 2)]),
        Some(3)
    );
    // A late, shorter message removes nothing.
    assert_eq!(log.append_entries(0, 0, &[e(1, 1)]), Some(1));
    assert_eq!(log.last_index(), 3);
    // Missing or mismatched predecessor, a gap, and terms going backwards.
    for (prev, prev_term, entries) in [
        (4, 2, vec![e(5, 2)]),
        (3, 1, vec![e(4, 2)]),
        (3, 2, vec![e(5, 2)]),
        (3, 2, vec![e(4, 1)]),
    ] {
        assert_eq!(log.append_entries(prev, prev_term, &entries), None);
        assert_eq!(log.last_index(), 3);
    }
    // A conflicting entry replaces everything from there on.
    assert_eq!(log.append_entries(1, 1, &[e(2, 3)]), Some(2));
    assert_eq!((log.last_index(), log.last_term()), (2, 3));

    let mut c = CommitTracker::new();
    c.follow_leader(9, 2);
    assert_eq!(c.commit_index, 2);
    c.follow_leader(1, 2);
    assert_eq!(c.commit_index, 2);
}
