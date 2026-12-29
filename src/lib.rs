//! abi-native: default Kavrion Native ABI 1 (KNA-1) personality.
//!
//! This crate is the default, always-present ABI path. It wraps the kernel's
//! KNA-1 syscall dispatcher and exposes the static personality descriptor
//! declared by the neutral `kavrion-abi` contract. It has no dependency on
//! Linux compatibility code.
//!
//! Security and performance model:
//! - status values are KNA-1 negative codes (`KvError::as_status`), never
//!   Linux `-errno`;
//! - the adapter only stores a function pointer and does not allocate;
//! - unknown syscalls return `NotSupported` and never cross another
//!   personality.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

use kavrion_abi::{AbiDescriptor, AbiPersonality, KvError};

/// Raw KNA-1 syscall handler signature: `(number, a1..a6) -> rax`.
pub type NativeSyscallHandler = fn(u64, u64, u64, u64, u64, u64, u64) -> i64;

/// Kernel-side KNA-1 personality adapter.
#[derive(Clone, Copy)]
pub struct NativePersonality {
    handler: NativeSyscallHandler,
}

impl NativePersonality {
    /// Wrap the kernel's KNA-1 dispatcher.
    pub const fn new(handler: NativeSyscallHandler) -> Self {
        Self { handler }
    }

    /// Static descriptor for the native personality.
    pub const fn descriptor() -> AbiDescriptor {
        AbiDescriptor::NATIVE
    }

    /// Convert a neutral error into a KNA-1 status value.
    pub const fn error_value(error: KvError) -> i64 {
        error.as_status()
    }
}

impl AbiPersonality for NativePersonality {
    fn descriptor(&self) -> AbiDescriptor {
        Self::descriptor()
    }

    fn dispatch(&self, number: u64, args: [u64; 6]) -> i64 {
        (self.handler)(number, args[0], args[1], args[2], args[3], args[4], args[5])
    }

    fn error_value(&self, error: KvError) -> i64 {
        Self::error_value(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kavrion_abi::ABI_CAP_LINUX_COMPAT;
    use kavrion_abi::syscall::nr;
    use kavrion_abi::{ABI_CAP_COEXISTENT, ABI_CAP_HANDLE_TRANSFER, ABI_CAP_NATIVE, AbiId};

    fn fake_dispatch(nr: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> i64 {
        nr as i64 + a1 as i64 + a2 as i64 + a3 as i64 + a4 as i64 + a5 as i64 + a6 as i64
    }

    #[test]
    fn descriptor_is_native_and_default() {
        let descriptor = NativePersonality::descriptor();
        assert_eq!(descriptor.id, AbiId::NATIVE);
        assert_eq!(descriptor.name, "kna-1");
        assert!(descriptor.has_capability(ABI_CAP_NATIVE));
        assert!(descriptor.has_capability(ABI_CAP_HANDLE_TRANSFER));
        assert!(descriptor.has_capability(ABI_CAP_COEXISTENT));
        assert!(!descriptor.has_capability(ABI_CAP_LINUX_COMPAT));
    }

    #[test]
    fn descriptor_tracks_current_kna_features() {
        use kavrion_abi::syscall::{KnaVersion, feature};

        let descriptor = NativePersonality::descriptor();
        let version = KnaVersion::CURRENT;
        assert_eq!(descriptor.abi_major, version.abi_major);
        assert_eq!(descriptor.abi_minor, version.abi_minor);
        for bit in [feature::HANDLE_FS, feature::TIMERS, feature::VM] {
            assert_eq!(version.features & bit, bit);
        }
        assert_eq!(version.features & feature::ASYNC_SOCKETS, 0);
    }

    #[test]
    fn adapter_routes_raw_registers_and_status_codes() {
        let personality = NativePersonality::new(fake_dispatch);
        assert!(personality.matches(AbiId::NATIVE));
        assert!(!personality.matches(AbiId::LINUX));
        assert_eq!(personality.dispatch(nr::VERSION, [1, 2, 3, 4, 5, 6]), 21);
        let error = KvError::NotFound;
        assert_eq!(personality.error_value(error), error.as_status());
        assert!(personality.error_value(error) < 0);
        assert_ne!(personality.error_value(error), -2);
    }
}
