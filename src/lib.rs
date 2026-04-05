use near_sdk::store::UnorderedMap;
use near_sdk::{env, near, AccountId, PanicOnDefault, NearSchema};

#[derive(Clone, Debug)]
#[near(serializers = [borsh])]
pub struct AnchorRecord {
    pub root: Vec<u8>,
    pub zcash_height: u64,
    pub near_timestamp: u64,
    pub near_block: u64,
}

#[near(serializers = [borsh])]
enum StorageKey {
    Anchors,
}

impl near_sdk::IntoStorageKey for StorageKey {
    fn into_storage_key(self) -> Vec<u8> {
        near_sdk::borsh::to_vec(&self).unwrap()
    }
}

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct Contract {
    owner: AccountId,
    anchors: UnorderedMap<Vec<u8>, AnchorRecord>,
}

#[near]
impl Contract {
    #[init]
    pub fn new(owner: AccountId) -> Self {
        assert!(!env::state_exists(), "already initialized");
        Self {
            owner,
            anchors: UnorderedMap::new(StorageKey::Anchors),
        }
    }

    pub fn register_anchor(&mut self, root: Vec<u8>, zcash_height: u64) {
        assert_eq!(env::predecessor_account_id(), self.owner, "owner only");
        assert_eq!(root.len(), 32, "root must be 32 bytes");
        assert!(self.anchors.get(&root).is_none(), "anchor already registered");

        let record = AnchorRecord {
            root: root.clone(),
            zcash_height,
            near_timestamp: env::block_timestamp(),
            near_block: env::block_height(),
        };
        self.anchors.insert(root, record);
    }

    pub fn is_anchor_registered(&self, root: Vec<u8>) -> (bool, u64) {
        match self.anchors.get(&root) {
            Some(record) => (true, record.zcash_height),
            None => (false, 0),
        }
    }

    pub fn get_anchor(&self, root: Vec<u8>) -> Option<AnchorRecordJson> {
        self.anchors.get(&root).map(|r| AnchorRecordJson {
            zcash_height: r.zcash_height,
            near_timestamp: r.near_timestamp,
            near_block: r.near_block,
        })
    }

    pub fn anchor_count(&self) -> u32 {
        self.anchors.len()
    }

    pub fn get_owner(&self) -> AccountId {
        self.owner.clone()
    }
}

#[derive(NearSchema)]
#[near(serializers = [json])]
pub struct AnchorRecordJson {
    pub zcash_height: u64,
    pub near_timestamp: u64,
    pub near_block: u64,
}
