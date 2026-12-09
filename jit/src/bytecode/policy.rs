//! Closed Tier 1 policy for the authoritative, build-generated opcode set.

pub const GENERATED_OPCODE_COUNT: usize = rquickjs_sys::QJSJIT_GENERATED_OPCODE_COUNT;
pub const GENERATED_OPCODE_FINGERPRINT: u64 = rquickjs_sys::QJSJIT_GENERATED_OPCODE_FINGERPRINT;

const _: () = {
    const EXPECTED_COUNT: usize = 252;
    const EXPECTED_FINGERPRINT: u64 = 0x05d5_c086_7521_c077;
    const fn str_eq(left: &str, right: &str) -> bool {
        let (left, right) = (left.as_bytes(), right.as_bytes());
        if left.len() != right.len() {
            return false;
        }
        let mut index = 0;
        while index < left.len() {
            if left[index] != right[index] {
                return false;
            }
            index += 1;
        }
        true
    }
    let opcodes = rquickjs_sys::QJSJIT_GENERATED_OPCODES;
    assert!(
        opcodes.len() == GENERATED_OPCODE_COUNT,
        "generated opcode count mismatch"
    );
    assert!(
        opcodes.len() == EXPECTED_COUNT,
        "QuickJS opcode count changed; audit and regenerate the closed Tier 1 policy"
    );
    assert!(
        audit::AUDITED_POLICIES.len() == EXPECTED_COUNT,
        "every opcode ID needs an explicit audited policy row"
    );
    assert!(
        GENERATED_OPCODE_FINGERPRINT == EXPECTED_FINGERPRINT,
        "QuickJS opcode metadata changed; audit and regenerate the closed Tier 1 policy"
    );
    let mut index = 0;
    while index < EXPECTED_COUNT {
        assert!(
            audit::AUDITED_POLICIES[index].id as usize == index,
            "audited opcode IDs must be dense and ordered"
        );
        assert!(
            opcodes[index].opcode as usize == index,
            "opcode IDs are not dense"
        );
        assert!(
            str_eq(audit::AUDITED_POLICIES[index].name, opcodes[index].name),
            "audited opcode name/ID drifted from QuickJS"
        );
        index += 1;
    }
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuditedOpcodePolicy {
    pub id: u8,
    pub name: &'static str,
    pub policy: Tier1Policy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HelperId {
    Dup,
    Free,
    ResolveConst,
    AtomValue,
    ToNumeric,
    ToBool,
    AddSlow,
    BinaryArithSlow,
    UnaryArithSlow,
    CompareSlow,
    GetProperty,
    SetProperty,
    GetElement,
    SetElement,
    ToPropertyKey,
    GetGlobal,
    Call,
    NewArray,
    NewObject,
    CallConstructor,
    Regexp,
    FClosure,
    GetVarRef,
    PutVarRef,
    CloseLocal,
    SetName,
    GenericOp,
    IteratorOp,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FallbackReason {
    UnsupportedOpcode,
    DirectEval,
    WithScope,
    Generator,
    Async,
    DynamicImport,
    ExplicitResourceManagement,
    ExceptionRegion,
    ClosureFrame,
    ExtendedFrame,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tier1Policy {
    Native,
    Helper(HelperId),
    Reject(FallbackReason),
}

mod audit {
    use super::*;
    include!("policy_audit.rs");
}

pub fn audited_opcode_policy_table() -> &'static [AuditedOpcodePolicy] {
    &audit::AUDITED_POLICIES
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tier1Rejection {
    pc: u32,
    reason: FallbackReason,
}

impl Tier1Rejection {
    pub(crate) const fn new(pc: u32, reason: FallbackReason) -> Self {
        Self { pc, reason }
    }

    pub const fn pc(self) -> u32 {
        self.pc
    }

    pub const fn reason(self) -> FallbackReason {
        self.reason
    }
}

pub fn tier1_policy(id: u8) -> Option<Tier1Policy> {
    audit::AUDITED_POLICIES
        .get(id as usize)
        .and_then(|entry| (entry.id == id).then_some(entry.policy))
}
