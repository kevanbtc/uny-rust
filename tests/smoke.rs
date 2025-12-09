use consensus::next_block_id;
use genesis::build_genesis;
use ledger::Ledger;
use state::ChainState;
use vm::VirtualMachine;

#[test]
fn smoke_chain_progression() {
    let chain_id = 8810;
    let (genesis_block, mut state) = build_genesis(chain_id);
    let mut ledger = Ledger::new();
    ledger.push_block(genesis_block).unwrap();

    let vm = VirtualMachine::new();
    let tx = common::Transaction::new("coordinator", "treasury", 1);
    let exec = vm.execute_block(&mut state, &[tx.clone()]).unwrap();
    let parent = ledger.latest_block().unwrap().id;
    let block = common::Block {
        id: next_block_id(parent),
        parent_id: parent,
        chain_id,
        transactions: vec![tx],
        events: exec.events,
    };
    ledger.push_block(block).unwrap();
    assert_eq!(ledger.height(), 2);
}
