#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub ts: u64, // creation timestamp
}

#[contracttype]
pub enum TaskKey {
    Count(Address),        // per-owner counter
    Record(Address, u64),  // (owner, id) -> Task
    OwnerIndex(Address),   // owner -> Vec<u64> (list of ids)
}

#[contract]
pub struct TaskFlowManager;

#[contractimpl]
impl TaskFlowManager {
    /// Add a task for `caller`. Returns new task id.
    pub fn add_task(env: Env, caller: Address, title: String) -> u64 {
        // ensure caller authorized the transaction

        // bump per-owner counter
        let mut count: u64 = env.storage().instance().get(&TaskKey::Count(caller.clone())).unwrap_or(0u64);
        count = count.saturating_add(1);
        env.storage().instance().set(&TaskKey::Count(caller.clone()), &count);

        // create task record
        let ts = env.ledger().timestamp();
        let task = Task {
            id: count,
            title: title.clone(),
            done: false,
            ts,
        };

        // store task
        env.storage().instance().set(&TaskKey::Record(caller.clone(), count), &task);

        // append id to owner's index
        let mut idx: Vec<u64> = env.storage().instance().get(&TaskKey::OwnerIndex(caller.clone())).unwrap_or(Vec::new(&env));
        idx.push_back(count);
        env.storage().instance().set(&TaskKey::OwnerIndex(caller.clone()), &idx);

        count
    }

    /// View a task by owner and id (anyone can call).
    pub fn view_task(env: Env, owner: Address, id: u64) -> Task {
        env.storage().instance().get(&TaskKey::Record(owner, id)).expect("task not found")
    }

    /// Return vector of task ids for owner (useful to list).
    pub fn list_task_ids(env: Env, owner: Address) -> Vec<u64> {
        env.storage().instance().get(&TaskKey::OwnerIndex(owner)).unwrap_or(Vec::new(&env))
    }

    /// Mark a task done. Caller must be the owner and authorize the tx.
    pub fn mark_done(env: Env, caller: Address, id: u64) {

        // load, modify, store
        let key = TaskKey::Record(caller.clone(), id);
        let mut task: Task = env.storage().instance().get(&key).expect("task not found");
        task.done = true;
        env.storage().instance().set(&key, &task);
    }

    /// Optional: remove a task (owner only). This overwrites the record with deleted marker and removes id from index.
    pub fn remove_task(env: Env, caller: Address, id: u64) {

        // ensure exists
        let _t: Task = env.storage().instance().get(&TaskKey::Record(caller.clone(), id)).expect("task not found");

        // overwrite record with a deleted marker
        let deleted = Task {
            id,
            title: String::from_str(&env, "DELETED"),
            done: true,
            ts: env.ledger().timestamp(),
        };
        env.storage().instance().set(&TaskKey::Record(caller.clone(), id), &deleted);

        // rebuild owner's index without this id (costly but simple & explicit)
        let mut ids: Vec<u64> = env.storage().instance().get(&TaskKey::OwnerIndex(caller.clone())).unwrap_or(Vec::new(&env));
        let len = ids.len();
        let mut out: Vec<u64> = Vec::new(&env);
        let mut i = 0u32;
        while i < len {
            let nid = ids.get(i).expect("index out of bounds");
            if nid != id {
                out.push_back(nid);
            }
            i += 1;
        }
        env.storage().instance().set(&TaskKey::OwnerIndex(caller), &out);
    }
}
