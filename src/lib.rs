//! Bus and CPU traits shared by the `cpu-*` crates.
//!
//! A CPU core only talks to its machine through these traits, so the same
//! core can be reused in several machines (the Z80 in a TI-83 and in a Mega
//! Drive, the 68000 in a TI-89 and in a Mega Drive...).
//!
//! Each CPU crate may extend these traits with what is specific to it, for
//! instance interrupt lines (`cpu-6502`) or interrupt acknowledge cycles.
//!
//! Timing follows one rule: the CPU tells the bus about every cycle it
//! spends, either through an access or through [`Bus8::tick`] /
//! [`Bus16::tick`]. A machine that needs cycle accuracy advances its other
//! components (video, sound, timers, DMA) from there.
#![no_std]
#![forbid(unsafe_code)]

/// 8-bit data bus with 16-bit addresses: 6502, Z80, SM83.
pub trait Bus8 {
    /// Reads one byte.
    fn read(&mut self, addr: u16) -> u8;

    /// Writes one byte.
    fn write(&mut self, addr: u16, value: u8);

    /// Reads one byte without any side effect, for debuggers and
    /// disassemblers. Default: 0.
    fn peek(&self, _addr: u16) -> u8 {
        0
    }

    /// Advances time by `cycles`, in the CPU's own unit. Default: does
    /// nothing. CPUs whose every cycle is an access (6502) never call it.
    fn tick(&mut self, _cycles: u32) {}
}

/// Separate I/O port space (`IN`/`OUT` on the Z80).
pub trait IoBus: Bus8 {
    /// Reads an I/O port. The full 16-bit address bus is passed.
    fn io_read(&mut self, port: u16) -> u8;

    /// Writes an I/O port. The full 16-bit address bus is passed.
    fn io_write(&mut self, port: u16, value: u8);
}

/// 16-bit big-endian data bus with 24- or 32-bit addresses: 68000.
pub trait Bus16 {
    fn read_byte(&mut self, addr: u32) -> u8;

    /// `addr` is always even.
    fn read_word(&mut self, addr: u32) -> u16;

    fn write_byte(&mut self, addr: u32, value: u8);

    /// `addr` is always even.
    fn write_word(&mut self, addr: u32, value: u16);

    /// Reads one word without any side effect. Default: 0.
    fn peek_word(&self, _addr: u32) -> u16 {
        0
    }

    /// Advances time by `cycles` CPU clocks. Default: does nothing.
    fn tick(&mut self, _cycles: u32) {}
}

/// Driver interface implemented by every CPU core, for a bus type `B`.
///
/// Cycles are counted in the CPU's own unit: cycles for the 6502,
/// T-states for the Z80, M-cycles for the SM83, clocks for the 68000.
pub trait Cpu<B: ?Sized> {
    /// Hardware reset.
    fn reset(&mut self, bus: &mut B);

    /// Executes one instruction (or one interrupt sequence) and returns the
    /// number of cycles it took.
    fn step(&mut self, bus: &mut B) -> u32;

    /// Total cycles executed since creation.
    fn cycles(&self) -> u64;
}
