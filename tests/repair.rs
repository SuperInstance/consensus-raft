use consensus_raft::commit::CommitTracker;
use consensus_raft::election::*;
use consensus_raft::log::LogStore;
use consensus_raft::membership::*;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Deliver messages in random order, some late or never. In no term may two
/// different nodes become leader.
#[test]
fn never_two_leaders_in_a_term() {
    let mut r = Rng(3);
    let log = LogStore::new();
    let mut elected = 0;
    for _ in 0..3000 {
        let n = 3 + r.below(3) as usize;
        let mut nodes: Vec<_> = (0..n as u64).map(|i| ElectionState::new(i, 150)).collect();
        let mut leaders = std::collections::HashMap::new();
        for _ in 0..200 {
            let a = r.below(n as u64) as usize;
            let b = r.below(n as u64) as usize;
            match r.below(10) {
                0 => {
                    start_election(&mut nodes[a]);
                }
                1..=6 if nodes[a].role == NodeRole::Candidate && a != b => {
                    let term = nodes[a].current_term;
                    if request_vote(&mut nodes[b], &log, a as u64, term, 0, 0) {
                        nodes[a].receive_vote(b as u64, term);
                    }
                    if nodes[a].become_leader(n) {
                        elected += 1;
                        let first = *leaders.entry(term).or_insert(a);
                        assert_eq!(first, a, "two leaders in term {term}");
                    }
                }
                7..=9 if nodes[a].role == NodeRole::Leader && a != b => {
                    let term = nodes[a].current_term;
                    receive_heartbeat(&mut nodes[b], a as u64, term);
                }
                _ => {}
            }
        }
    }
    assert!(elected > 1000, "{elected}");
}

#[test]
fn a_heartbeat_does_not_free_the_vote() {
    let log = LogStore::new();
    let mut s = ElectionState::new(3, 150);
    assert!(request_vote(&mut s, &log, 1, 1, 0, 0));
    receive_heartbeat(&mut s, 1, 1);
    assert!(!request_vote(&mut s, &log, 2, 1, 0, 0));
}

#[test]
fn a_candidate_with_an_older_log_is_refused() {
    let mut log = LogStore::new();
    log.append(2, vec![1]);
    let mut s = ElectionState::new(3, 150);
    assert!(!request_vote(&mut s, &log, 1, 5, 0, 0));
    assert!(!request_vote(&mut s, &log, 1, 5, 9, 1));
    assert!(request_vote(&mut s, &log, 2, 5, 1, 2));
}

#[test]
fn repeated_ids_count_once() {
    let c = || MembershipConfig::new(vec![1, 2, 3]);
    let mut j = JointConsensus::new(c(), c());
    assert!(!j.is_joint_majority(&[1, 1], &[1, 1]));
    assert!(!j.complete());
    assert!(j.enter_joint());
    assert!(j.effective_config().is_none());
}

#[test]
fn commit_tracker_survives_bad_input() {
    let mut log = LogStore::new();
    log.append(1, vec![1]);
    let mut c = CommitTracker::new();
    assert!(c.try_advance(&[u64::MAX, u64::MAX], 3, 1, &log));
    assert_eq!(c.commit_index, 1);
    assert!(!CommitTracker::new().try_advance(&[1, 1, 1], 1, 1, &log));
    c.commit_index = 3;
    assert_eq!(c.apply_entries(&log), vec![vec![1]]);
    assert_eq!(c.last_applied, 1);
}

#[test]
fn the_last_term_is_not_reused() {
    let mut s = ElectionState::new(3, 150);
    s.current_term = u64::MAX;
    s.voted_for = Some(1);
    assert_eq!(s.become_candidate(), u64::MAX);
    assert_eq!(s.voted_for, Some(1));
}

#[test]
fn a_full_commit_index_does_not_overflow() {
    let mut c = CommitTracker::new();
    c.commit_index = u64::MAX;
    assert!(!c.try_advance(&[1], 1, 1, &LogStore::new()));
}
