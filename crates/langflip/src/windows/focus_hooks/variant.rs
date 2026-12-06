//! Owns the native VARIANT values returned by MSAA. Windows 101 no longer clears them on drop.

use super::super::{STATE_SYSTEM_PROTECTED, VARIANT};
use windows::Win32::System::Variant::{VariantClear, VariantToInt32};

#[derive(Default)]
pub(super) struct OwnedVariant(VARIANT);

impl From<VARIANT> for OwnedVariant {
    fn from(value: VARIANT) -> Self {
        Self(value)
    }
}

impl OwnedVariant {
    pub(super) fn raw(&self) -> &VARIANT {
        &self.0
    }

    pub(super) fn raw_mut(&mut self) -> &mut VARIANT {
        &mut self.0
    }

    pub(super) fn is_protected(&self) -> bool {
        unsafe { VariantToInt32(self.raw()) }
            .is_ok_and(|flags| flags as u32 & STATE_SYSTEM_PROTECTED != 0)
    }
}

impl Drop for OwnedVariant {
    fn drop(&mut self) {
        // SAFETY: this wrapper exclusively owns an initialized VARIANT.
        let _ = unsafe { VariantClear(self.raw_mut()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::ManuallyDrop;
    use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_I4};

    fn flags(value: u32) -> OwnedVariant {
        OwnedVariant::from(VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_I4,
                    Anonymous: VARIANT_0_0_0 { lVal: value as i32 },
                    ..Default::default()
                }),
            },
        })
    }

    #[test]
    fn protected_state_uses_the_native_integer_conversion() {
        assert!(flags(STATE_SYSTEM_PROTECTED).is_protected());
        assert!(flags(STATE_SYSTEM_PROTECTED | 1).is_protected());
        assert!(!flags(1).is_protected());
        assert!(!OwnedVariant::default().is_protected());
    }
}
