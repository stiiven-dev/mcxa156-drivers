# GPIO Interrupt Investigation Report

**Target:** NXP MCXA156 (`thumbv8m.main-none-eabihf`)  
**Author:** `github.com/stiiven-dev`  
**Investigation Commit:** `1f942d10e1c239023249676f52da124ee374ab18`

---

## Symptom

Configuring a falling-edge GPIO interrupt (`P3_8` / `GPIO3`, IRQ 74) properly set the peripheral interrupt flag (`ISFR`) and NVIC enabled/pending bits, and woke the CPU from `WFI`. However, execution never branched into the `GPIO3` interrupt handler.

## Root Cause

Global interrupts were masked at the CPU core level (`PRIMASK = 1`) before application code began executing.

On ARM Cortex-M, an enabled pending interrupt still wakes the core from `WFI` when `PRIMASK = 1`, leaving the NVIC pending bit latched without preempting into the ISR.

## Investigation & Proof

1. **Vector Table & Security State Check:** Verified that `VTOR_S`, NVIC `ITNS`, and the `GPIO3` vector table entry (`0x1438 <GPIO3>`) all pointed to the correct Secure handler.
2. **Pre-init `PRIMASK` Capture:** Added a `__pre_init` assembly hook placed at the very start of `Reset` (`0x1a4: bl 1428 <__pre_init>`) to snapshot `PRIMASK` into an uninitialized static (`PRIMASK_AT_BOOT` at `0x20000004`) via `mrs r0, PRIMASK` before `.bss`/`.data` initialization or Rust startup ran.
3. **Disassembly Inspection:** Confirmed that `cortex-m-rt`'s `Reset` sequence does not emit a `cpsie i` instruction before branching to `main` (`0x1dc: bl 1594 <main>`).
4. **Result:** `PRIMASK_AT_BOOT` read **`1`**, confirming the core entered `Reset` with global interrupts already masked.

### Diagnostic Snippet Used

```rust
#[unsafe(no_mangle)]
#[unsafe(link_section = ".uninit.PRIMASK_AT_BOOT")]
static mut PRIMASK_AT_BOOT: MaybeUninit<u32> = MaybeUninit::uninit();

global_asm!(
    ".section .text.__pre_init, \"ax\"",
    ".global __pre_init",
    ".thumb_func",
    "__pre_init:",
    "mrs r0, primask",
    "ldr r1, ={slot}",
    "str r0, [r1]",
    "bx lr",
    slot = sym PRIMASK_AT_BOOT,
);
```

## Resolution

Explicitly called `unsafe { cortex_m::interrupt::enable() }` (`cpsie i`) after configuring the falling-edge pin interrupt and unmasking the NVIC line. This clears `PRIMASK` to `0` so the core immediately accepts and dispatches the pending `GPIO3` interrupt.
