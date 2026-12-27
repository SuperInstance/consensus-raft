fn main() {
    use consensus_raft::election::{receive_heartbeat, start_election};
    use consensus_raft::state::RaftNode;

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
}
