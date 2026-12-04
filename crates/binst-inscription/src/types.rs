//! Typed BINST entity types deserialized from inscription JSON bodies.
//!
//! These mirror the JSON schema at `schema/binst-metaprotocol.json`.

use serde::{Deserialize, Serialize};

/// Top-level discriminated union — the JSON body of any `binst` inscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum BinstEntity {
    #[serde(rename = "institution")]
    Institution(InstitutionBody),

    #[serde(rename = "process_template")]
    ProcessTemplate(ProcessTemplateBody),

    #[serde(rename = "process_instance")]
    ProcessInstance(ProcessInstanceBody),

    #[serde(rename = "step_execution")]
    StepExecution(StepExecutionBody),

    #[serde(rename = "state_digest")]
    StateDigest(StateDigestBody),
}

/// JSON body for a `type: "institution"` inscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstitutionBody {
    /// Schema version (must be 0 for pilot).
    pub v: u32,

    /// Institution display name.
    pub name: String,

    /// x-only Taproot pubkey of the admin (64 hex chars).
    pub admin: String,

    /// Citrea Institution.sol contract address (optional, set after deploy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citrea_contract: Option<String>,

    /// Rune ID for membership token (optional, set after etching).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_rune: Option<String>,

    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Optional website URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,

    /// Compiled miniscript vault address for this institution's admin key
    /// (testnet4: `tb1p…`, mainnet: `bc1p…`).
    ///
    /// The inscription sat itself stays at the wallet's plain P2TR address so
    /// Ordinals indexers can discover it by wallet address.  This field is the
    /// protocol-layer anchor for the vault — written into the JSON body at
    /// inscription time and verified by the BINST decoder off-chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vault: Option<String>,
}

/// A step definition within a process template inscription.
///
/// v0 steps carry `name` and an optional `action_type`. v1 catalog steps
/// (`v: 1`, see `$defs/process_template_v1` in the schema) add `step`,
/// `role` and `params`; plain steps in a v1 template leave them out.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StepDef {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,

    /// v1: step type ID from the cited catalog, e.g. `nostr.zap@1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,

    /// v1: role slug that performs the step, e.g. `example-treasurer`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,

    /// v1: params of the step type, checked against the cited catalog by
    /// readers that load it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Map<String, serde_json::Value>>,
}

impl StepDef {
    /// A v0-style step: a name and an optional action type.
    pub fn plain(name: impl Into<String>, action_type: Option<String>) -> Self {
        Self { name: name.into(), action_type, step: None, role: None, params: None }
    }

    /// True when this step cites a catalog step type (a v1 catalog step).
    pub fn is_catalog_step(&self) -> bool {
        self.step.is_some()
    }
}

/// The step catalog a v1 process template cites.
///
/// The schema requires the pinned form `{ "id", "sha256" }`. The parser also
/// accepts the bare ID string (`"binst-steps@1"`) that early binst-next
/// builds wrote, so those bodies still load; such a citation is unpinned.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum CatalogRef {
    /// `{ "id": "binst-steps@1", "sha256": "<hex>", "inscription_id"?: "<id>" }`
    Pinned {
        id: String,
        /// SHA-256 (lowercase hex) of the exact catalog JSON bytes.
        sha256: String,
        /// The inscription carrying the catalog, once it is inscribed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        inscription_id: Option<String>,
    },
    /// Bare catalog ID, not schema-valid: it does not pin the catalog bytes.
    Unpinned(String),
}

impl CatalogRef {
    /// The catalog ID, e.g. `binst-steps@1`.
    pub fn id(&self) -> &str {
        match self {
            CatalogRef::Pinned { id, .. } => id,
            CatalogRef::Unpinned(id) => id,
        }
    }

    /// The pinned SHA-256, if the citation carries one.
    pub fn sha256(&self) -> Option<&str> {
        match self {
            CatalogRef::Pinned { sha256, .. } => Some(sha256),
            CatalogRef::Unpinned(_) => None,
        }
    }
}

/// JSON body for a `type: "process_template"` inscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProcessTemplateBody {
    pub v: u32,
    pub name: String,

    /// Inscription ID of the parent institution (`<txid>i0`).
    /// Layer 1 JSON reference — matches the Ordinals parent tag (tag 3) in the
    /// envelope so decoders can link the template to its institution without
    /// scanning the full UTXO set.
    pub institution_id: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub citrea_contract: Option<String>,

    /// v1: the step catalog the steps cite. Absent in v0 templates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog: Option<CatalogRef>,

    pub steps: Vec<StepDef>,
}

/// JSON body for a `type: "process_instance"` inscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProcessInstanceBody {
    pub v: u32,

    /// Inscription ID of the parent process template (`<txid>i0`).
    /// Layer 1 JSON reference — matches the Ordinals parent tag (tag 3) in the
    /// envelope so decoders can link the instance to its template without
    /// scanning the full UTXO set.
    pub template_id: String,

    /// x-only Taproot pubkey of the instance creator.
    pub creator: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub citrea_contract: Option<String>,
}

/// JSON body for a `type: "step_execution"` inscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StepExecutionBody {
    pub v: u32,
    pub step_index: u64,
    pub status: String,

    /// x-only Taproot pubkey of the actor.
    pub actor: String,

    /// SHA-256 of step evidence data (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_hash: Option<String>,
}

/// L2 block range covered by a state digest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct L2BlockRange {
    pub from: u64,
    pub to: u64,
}

/// Activity summary within a digest window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DigestSummary {
    pub instances_created: u64,
    pub instances_completed: u64,
    pub steps_executed: u64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_added: Option<u64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_removed: Option<u64>,
}

/// A pointer to a Bitcoin DA inscription (SequencerCommitment).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DaAnchor {
    pub btc_block: u64,
    pub btc_txid: String,
    pub seq_index: u64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub l2_end_block: Option<u64>,
}

/// A contract reference within a digest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DigestContract {
    pub address: String,
    pub role: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// JSON body for a `type: "state_digest"` inscription.
///
/// Periodic index inscription that links institution activity to Bitcoin DA.
/// Parent inscription MUST be the institution inscription.
/// Forms a linked list via `prev_digest` for efficient catch-up.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateDigestBody {
    pub v: u32,

    /// Inscription ID of the parent institution.
    pub institution: String,

    /// L2 block range covered by this digest.
    pub l2_block_range: L2BlockRange,

    /// Aggregate activity counts.
    pub summary: DigestSummary,

    /// Keccak-256 of concatenated storage roots (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_root: Option<String>,

    /// Bitcoin DA inscriptions covering the L2 range.
    pub da_anchors: Vec<DaAnchor>,

    /// Contracts active in this window (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts: Option<Vec<DigestContract>>,

    /// Previous state_digest inscription ID (linked list).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_digest: Option<String>,
}

/// Parse a JSON string into a typed BINST entity.
pub fn parse_binst_body(json: &str) -> Result<BinstEntity, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_institution() {
        let json = r#"{
            "v": 0,
            "type": "institution",
            "name": "Acme Financial",
            "admin": "a3f4b2c1d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2",
            "citrea_contract": "0x1234567890abcdef1234567890abcdef12345678"
        }"#;

        let entity = parse_binst_body(json).unwrap();
        match entity {
            BinstEntity::Institution(inst) => {
                assert_eq!(inst.name, "Acme Financial");
                assert_eq!(inst.v, 0);
                assert_eq!(inst.citrea_contract.as_deref(), Some("0x1234567890abcdef1234567890abcdef12345678"));
            }
            _ => panic!("Expected Institution"),
        }
    }

    #[test]
    fn parse_process_template() {
        let json = r#"{
            "v": 0,
            "type": "process_template",
            "name": "KYC Onboarding",
            "institution_id": "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0",
            "steps": [
                { "name": "ID Upload", "action_type": "upload" },
                { "name": "Verification", "action_type": "verification" },
                { "name": "Approval", "action_type": "approval" }
            ]
        }"#;

        let entity = parse_binst_body(json).unwrap();
        match entity {
            BinstEntity::ProcessTemplate(tmpl) => {
                assert_eq!(tmpl.name, "KYC Onboarding");
                assert_eq!(tmpl.institution_id, "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0");
                assert_eq!(tmpl.steps.len(), 3);
                assert_eq!(tmpl.steps[0].action_type.as_deref(), Some("upload"));
            }
            _ => panic!("Expected ProcessTemplate"),
        }
    }

    #[test]
    fn parse_process_template_v1() {
        let json = r#"{
            "v": 1,
            "type": "process_template",
            "name": "example-membership-dues",
            "institution_id": "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0",
            "catalog": { "id": "binst-steps@1", "sha256": "d154e01381a683fdca7a024106a99f88251e8727a6397c7bdcaa12605392accb" },
            "steps": [
                { "name": "example-dues-zap", "action_type": "payment", "step": "nostr.zap@1",
                  "role": "example-member", "params": { "amount_msat": 21000 } },
                { "name": "ack", "action_type": "approval" }
            ]
        }"#;

        let BinstEntity::ProcessTemplate(tmpl) = parse_binst_body(json).unwrap() else {
            panic!("Expected ProcessTemplate");
        };
        assert_eq!(tmpl.v, 1);
        let catalog = tmpl.catalog.as_ref().unwrap();
        assert_eq!(catalog.id(), "binst-steps@1");
        assert_eq!(catalog.sha256(), Some("d154e01381a683fdca7a024106a99f88251e8727a6397c7bdcaa12605392accb"));
        let zap = &tmpl.steps[0];
        assert!(zap.is_catalog_step());
        assert_eq!(zap.step.as_deref(), Some("nostr.zap@1"));
        assert_eq!(zap.role.as_deref(), Some("example-member"));
        assert_eq!(zap.params.as_ref().unwrap()["amount_msat"], 21000);
        assert!(!tmpl.steps[1].is_catalog_step());

        // Round trip keeps every v1 field.
        let again = serde_json::to_string(&BinstEntity::ProcessTemplate(tmpl.clone())).unwrap();
        assert_eq!(parse_binst_body(&again).unwrap(), BinstEntity::ProcessTemplate(tmpl));
    }

    #[test]
    fn unpinned_catalog_id_still_parses() {
        // Early binst-next builds wrote the bare catalog ID; readers keep loading them.
        let json = r#"{"v":1,"type":"process_template","name":"t","institution_id":"x",
            "catalog":"binst-steps@1",
            "steps":[{"name":"s","action_type":"payment","step":"ln.bolt11-pay@1","role":"payer","params":{}}]}"#;
        let BinstEntity::ProcessTemplate(tmpl) = parse_binst_body(json).unwrap() else { panic!() };
        assert_eq!(tmpl.catalog, Some(CatalogRef::Unpinned("binst-steps@1".into())));
        assert_eq!(tmpl.catalog.unwrap().sha256(), None);
    }

    #[test]
    fn v0_template_serializes_without_v1_fields() {
        let tmpl = ProcessTemplateBody {
            v: 0,
            name: "KYC".into(),
            institution_id: "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0".into(),
            description: None,
            citrea_contract: None,
            catalog: None,
            steps: vec![StepDef::plain("Upload", Some("upload".into()))],
        };
        let out = serde_json::to_string(&BinstEntity::ProcessTemplate(tmpl)).unwrap();
        assert!(!out.contains("catalog") && !out.contains("\"step\"") && !out.contains("role") && !out.contains("params"), "{out}");
    }

    #[test]
    fn parse_step_execution() {
        let json = r#"{
            "v": 0,
            "type": "step_execution",
            "step_index": 0,
            "status": "completed",
            "actor": "b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2",
            "data_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        }"#;

        let entity = parse_binst_body(json).unwrap();
        match entity {
            BinstEntity::StepExecution(step) => {
                assert_eq!(step.step_index, 0);
                assert_eq!(step.status, "completed");
                assert!(step.data_hash.is_some());
            }
            _ => panic!("Expected StepExecution"),
        }
    }

    #[test]
    fn parse_process_instance() {
        let json = r#"{
            "v": 0,
            "type": "process_instance",
            "template_id": "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0",
            "creator": "b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2"
        }"#;

        let entity = parse_binst_body(json).unwrap();
        match entity {
            BinstEntity::ProcessInstance(inst) => {
                assert_eq!(inst.template_id, "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0");
                assert_eq!(inst.creator, "b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2");
            }
            _ => panic!("Expected ProcessInstance"),
        }
    }

    #[test]
    fn reject_unknown_type() {
        let json = r#"{ "v": 0, "type": "unknown_entity", "name": "test" }"#;
        assert!(parse_binst_body(json).is_err());
    }

    #[test]
    fn parse_state_digest() {
        let json = r#"{
            "v": 0,
            "type": "state_digest",
            "institution": "9fc9870038becdae3b9a654ccdfcea9b90108cd098c06098fd34f5af55247511i0",
            "l2_block_range": { "from": 23971029, "to": 23972028 },
            "summary": {
                "instances_created": 1,
                "instances_completed": 1,
                "steps_executed": 4
            },
            "da_anchors": [
                {
                    "btc_block": 127747,
                    "btc_txid": "ce8a015b670a47ade22cacba193cfbf5fba535752fb3c2c738bd2f7bcfc468c2",
                    "seq_index": 16697,
                    "l2_end_block": 23972028
                }
            ],
            "contracts": [
                { "address": "0x2066B17e0e6bD9AB1bbC76A146f68eBfca7C6f4f", "role": "instance" }
            ]
        }"#;

        let entity = parse_binst_body(json).unwrap();
        match entity {
            BinstEntity::StateDigest(digest) => {
                assert_eq!(digest.institution, "9fc9870038becdae3b9a654ccdfcea9b90108cd098c06098fd34f5af55247511i0");
                assert_eq!(digest.l2_block_range.from, 23971029);
                assert_eq!(digest.l2_block_range.to, 23972028);
                assert_eq!(digest.summary.instances_created, 1);
                assert_eq!(digest.summary.steps_executed, 4);
                assert_eq!(digest.da_anchors.len(), 1);
                assert_eq!(digest.da_anchors[0].btc_block, 127747);
                assert!(digest.prev_digest.is_none());
            }
            _ => panic!("Expected StateDigest"),
        }
    }
}
