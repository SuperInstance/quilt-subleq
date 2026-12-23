//! quilt-subleq — Quilt as Subleq, Subleq as Quilt.
//!
//! The smallest computer that can run a Quilt cell. One instruction
//! (`mem[B] -= mem[A]; branch if <= 0`). Every Quilt opcode compiles
//! to a small Subleq program on the local tape.
//!
//! ## Architecture
//!
//! - [`subleq`] — pure Subleq machine (interpreter)
//! - [`block`] — typed pointers (Memory/Cell/Port)
//! - [`scaling`] — scaling context that resolves any BlockRef to a unified block
//! - [`cell`] — Quilt cell backed by a Subleq program
//! - [`port`] — port registry for cross-quilt calls
//! - [`quilt_as_subleq`] — 11 Quilt opcodes compiled to Subleq
//!
//! ## Canonical encoding
//!
//! The caller pre-places values at known addresses (the "value well"):
//!
//! | Address | Name | Purpose |
//! |---------|------|---------|
//! | 90 | ZERO_LOC | Holds 0 (for clearing) |
//! | 91 | VALUE_LOC | Holds -value (for BIND/LINK) |
//! | 92 | NEG_ONE_LOC | Holds -1 (for EFFECT/increment) |
//!
//! Then BIND/LINK/EFFECT are 1 instruction. VIEW is 2. PROOF/ROUTE/CRDT/
//! WORLD/TIME are stubbed (substrate-level semantics are witness-only).
//!
//! # Example
//!
//! ```
//! use quilt_subleq::subleq::Machine;
//! use quilt_subleq::quilt_as_subleq;
//!
//! // Subleq: mem[B] -= mem[A]; if mem[B] <= 0, jump to C.
//! // This program subtracts mem[3] from itself (A==B), yielding 0,
//! // which triggers the branch to the halt cell at address 6.
//! let mut m = Machine::new(vec![3, 3, 6, 7, 0, 0, -1]);
//! let steps = m.run().unwrap();
//! assert_eq!(m.dump(None)[3], 0);      // 7 - 7 = 0
//! assert_eq!(steps, 1);
//!
//! // Compile a Quilt BIND to its Subleq encoding (3 cells + halt).
//! // The caller pre-places -value at VALUE_LOC=91 on the tape.
//! let prog = quilt_as_subleq::bind_program(10, 42);
//! assert_eq!(prog.len(), 6);
//! assert_eq!(prog[0], quilt_as_subleq::VALUE_LOC as i64);
//! ```

pub mod block;
pub mod cell;
pub mod port;
pub mod quilt_as_subleq;
pub mod scaling;
pub mod subleq;

#[cfg(test)]
mod tests;
