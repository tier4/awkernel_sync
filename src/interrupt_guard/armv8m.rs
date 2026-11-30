//! Interrupt control for Armv8-M Mainline (e.g. Cortex-M33/M55/M85).
//!
//! Interrupts are masked with PRIMASK. While PRIMASK is set, all exceptions
//! with configurable priority are masked; only NMI and HardFault can still be
//! taken. The flag returned by [`get_flag`] is the raw PRIMASK value, whose
//! bit 0 is set when interrupts are disabled.
//!
//! The `asm!` blocks intentionally do not use `nomem`, so that they also act
//! as compiler barriers and memory accesses are not moved across them.

use core::arch::asm;

/// PRIMASK.PM: interrupts with configurable priority are masked when set.
const PRIMASK_PM: usize = 1;

#[inline(always)]
pub fn get_flag() -> usize {
    let v: usize;
    unsafe { asm!("mrs {}, primask", out(reg) v, options(nostack, preserves_flags)) };
    v
}

#[inline(always)]
pub fn disable() {
    // A CPS instruction that raises the execution priority is
    // self-synchronizing, so no ISB is needed here.
    unsafe { asm!("cpsid i", options(nostack, preserves_flags)) };
}

#[inline(always)]
pub fn set_flag(flag: usize) {
    if flag & PRIMASK_PM == 0 {
        // Enabling interrupts: an interrupt that became pending while they
        // were disabled is taken right after this instruction.
        unsafe { asm!("cpsie i", options(nostack, preserves_flags)) };
    } else {
        disable();
    }
}

#[inline(always)]
pub fn are_enabled() -> bool {
    (get_flag() & PRIMASK_PM) == 0
}
