//! The architectured timer: `CNTFRQ` and the EL1 physical timer.
//!
//! Pre-DXE bring-up arms the EL1 physical timer so the DXE core has a ticking
//! source once it unmasks interrupts.

/// The counter frequency in Hz, from `CNTFRQ_EL0`.
pub fn frequency() -> u64 {
    let value: u64;
    // SAFETY: reading the counter frequency register has no side effects.
    unsafe { core::arch::asm!("mrs {}, cntfrq_el0", out(reg) value, options(nomem, nostack)) };
    value
}

/// The timer's period: ten milliseconds.
pub fn period_ticks() -> u64 {
    frequency() / 100
}

/// Arms the EL1 physical timer to fire after `ticks` counter ticks.
pub fn arm(ticks: u64) {
    // SAFETY: the timer registers are writable at EL1 once EL2 has handed the
    // physical timer over (`CNTHCTL_EL2`), which the EL2 drop does.
    unsafe {
        core::arch::asm!(
            "msr cntp_tval_el0, {ticks}",
            "mov x1, #1",           // ENABLE
            "msr cntp_ctl_el0, x1",
            "isb",
            ticks = in(reg) ticks,
            out("x1") _,
            options(nostack)
        );
    }
}
