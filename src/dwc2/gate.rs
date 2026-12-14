//! The core clock and reset pins, and the U5 HS transceiver's independent
//! `phy-clock` and `phy-enable`. Only the latter two remove its pull-up.
//!
//! On an STM32 these are `RCC_AHB2ENR.OTGFSEN` and `RCC_AHB2RSTR.OTGFSRST` —
//! bit 12 of each on an STM32L476 (`RCC_AHB2ENR_OTGFSEN_Pos`,
//! `RCC_AHB2RSTR_OTGFSRST_Pos` in ST's `stm32l476xx.h`; RM0351 §6.4.17: "Bit 12
//! OTGFSEN: OTG full speed clock enable", §6.4.11: "Bit 12 OTGFSRST: USB OTG FS
//! reset").
//!
//! # The rules, and where they come from
//!
//! They are `dev::stm32::gate`'s, restated rather than imported: that module
//! is compiled only with the `dev-stm32-*` features, and this controller is a
//! Synopsys core that an ST part happens to instantiate. The behaviour is the
//! one ST documents under every peripheral clock enable register and that
//! module cites:
//!
//! | | |
//! | --- | --- |
//! | an undrawn `enable` | the block is clocked — a board that models no clock controller is not a board whose peripherals are all off |
//! | `enable` low | a read returns zero, a write is dropped, and nothing is reset |
//! | | anything the block counts stops where it is: no frames in host mode |
//! | `reset` rising | the register file returns to its reset values, which soft-disconnects the device half |
//! | `reset` high | the block stays deaf until it is let go |
//!
//! # The bus side of a gated core: this model's choice
//!
//! The manuals say what a gated peripheral's *registers* do. What the USB
//! side of this core does with its clock stopped is not in RM0351's OTG
//! chapter, so this is a decision and not a citation: **a core with no clock
//! answers no token and latches no bus event.** A `SETUP`, `IN` or `OUT` gets
//! silence, which a host sees as a transaction error; a bus reset or a
//! start-of-frame changes nothing. The pull-up is the transceiver's and is
//! not touched, so the device stays *connected* — the gate removes a clock,
//! it does not unplug a cable — and the registers are as they were when the
//! clock comes back. The same reasoning as the frame timer: a block with no
//! clock cannot change a flip-flop.
//!
//! It matters for more than fidelity. A board that never enables the block
//! must not pay for it: an ungated host-mode core runs a frame every
//! `HFIR.FRIVL` clocks from reset, which is an event every 1.25 ms in a
//! machine whose firmware never asked for USB.
//!
//! # Why the level is not serialized
//!
//! For the reason the STM32 gate gives: the level belongs to the controller
//! that drives it, which republishes every gate pin after its own `load`.

use alloc::sync::{Arc, Weak};
use alloc::vec::Vec;

use rsemu_core::device::SinkPin;
use rsemu_core::sync::{AtomicBool, LockRank, Mutex, Ordering};
use rsemu_core::wire::{FanIn, Level, Resolve, WireId, WireSink};

use super::{Dwc2, Variant};

/// The name of the clock-enable input.
pub const ENABLE_PIN: &str = "enable";

/// The name of the block-reset input.
pub const RESET_PIN: &str = "reset";

/// `SYSCFG_OTGHSPHYCR.EN` on the STM32U5 OTG_HS (RM0456 §15.3.12).
pub const PHY_ENABLE_PIN: &str = "phy-enable";

/// `RCC_AHB2ENR1.OTGHSPHYEN` on the STM32U5 OTG_HS (RM0456 §11).
pub const PHY_CLOCK_PIN: &str = "phy-clock";

/// The levels driven by a clock controller and the PHY control logic.
#[derive(Debug)]
pub struct ClockGate {
    /// Whether a board drew an `enable` wire at all. Topology, not state.
    wired: AtomicBool,
    /// The clock-enable bit, as the wire last delivered it.
    clocked: AtomicBool,
    /// The reset bit, as the wire last delivered it.
    in_reset: AtomicBool,
    /// The U5 HS transceiver has its own clock and enable. Either
    /// defaults high until a wire is drawn, then follows its driver.
    phy_enable: AtomicBool,
    phy_clock: AtomicBool,
    /// The pins built for this gate. A net holds a sink weakly, so the strong
    /// reference has to live somewhere.
    pins: Mutex<Vec<Arc<GatePin>>>,
}

impl Default for ClockGate {
    fn default() -> ClockGate {
        ClockGate::new()
    }
}

impl ClockGate {
    /// A gate nothing drives: clocked, not in reset.
    #[must_use]
    pub fn new() -> ClockGate {
        ClockGate {
            wired: AtomicBool::new(false),
            clocked: AtomicBool::new(false),
            in_reset: AtomicBool::new(false),
            phy_enable: AtomicBool::new(true),
            phy_clock: AtomicBool::new(true),
            pins: Mutex::with_rank(LockRank::WIRE, Vec::new()),
        }
    }

    /// Whether the block has a bus clock. True for an unwired gate.
    #[must_use]
    pub fn clocked(&self) -> bool {
        !self.wired.load(Ordering::Relaxed) || self.clocked.load(Ordering::Relaxed)
    }

    pub(super) fn phy_powered(&self) -> bool {
        self.phy_enable.load(Ordering::Relaxed) && self.phy_clock.load(Ordering::Relaxed)
    }

    /// Whether the reset line is being held.
    #[must_use]
    pub fn in_reset(&self) -> bool {
        self.in_reset.load(Ordering::Relaxed)
    }

    /// Whether the register block answers at all: clocked and not held in
    /// reset.
    #[must_use]
    pub fn live(&self) -> bool {
        self.clocked() && !self.in_reset()
    }

    /// Drive `enable` directly — the route a test with no clock controller
    /// takes. Driving the pin at all is what makes it load-bearing.
    pub fn set_enable(&self, high: bool) {
        self.wired.store(true, Ordering::Relaxed);
        self.clocked.store(high, Ordering::Relaxed);
    }

    /// Record `reset`'s level and nothing else: for the core, which resets
    /// itself when it reaches the edge (`Dwc2::gate_edge`).
    pub(super) fn set_reset(&self, high: bool) {
        self.in_reset.store(high, Ordering::Relaxed);
    }
}

/// Which input a pin drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Input {
    Enable,
    Reset,
    PhyEnable,
    PhyClock,
}

/// One gate input, as something a wire can drive.
///
/// Holds its core **weakly**: the core owns the pin through its
/// [`ClockGate`], so a strong reference back would be a cycle.
#[derive(Debug)]
pub struct GatePin {
    owner: Weak<Dwc2>,
    which: Input,
    inputs: FanIn,
}

impl WireSink for GatePin {
    fn set_level(&self, src: WireId, _line: u32, level: Level) {
        self.inputs.set(src, level);
        let high = self.inputs.resolve(Resolve::Or).is_high();
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        // The clock controller drives these after its own critical section,
        // so taking the register lock here is in order.
        let gate = owner.clock_gate();
        // An external PHY edge changes the pull-up immediately, independent
        // of the host frame timer and core register clock. Its level is
        // re-driven on load by SYSCFG or RCC.
        let edge = match self.which {
            Input::Enable => gate.clocked() != high,
            Input::Reset => gate.in_reset() != high,
            Input::PhyEnable | Input::PhyClock => {
                let pin = if self.which == Input::PhyEnable {
                    &gate.phy_enable
                } else {
                    &gate.phy_clock
                };
                if pin.swap(high, Ordering::Relaxed) != high {
                    owner.settle_gadget();
                }
                return;
            }
        };
        if edge {
            // The core places the edge, and records the level itself.
            owner.gate_edge(self.which == Input::Reset, high);
        } else {
            owner.regate();
        }
    }
}

/// Resolve a gate or PHY input by name.
#[must_use]
pub fn sink(owner: &Arc<Dwc2>, port: &str, sources: &[WireId]) -> Option<SinkPin> {
    let which = match port {
        ENABLE_PIN => Input::Enable,
        RESET_PIN => Input::Reset,
        PHY_ENABLE_PIN if owner.variant() == Variant::U5Hs => {
            owner
                .clock_gate()
                .phy_enable
                .store(false, Ordering::Relaxed);
            Input::PhyEnable
        }
        PHY_CLOCK_PIN if owner.variant() == Variant::U5Hs => {
            owner.clock_gate().phy_clock.store(false, Ordering::Relaxed);
            Input::PhyClock
        }
        _ => return None,
    };
    if which == Input::Enable {
        // Drawing the wire is the assertion that a clock controller owns this
        // clock, and an enable bit resets low.
        owner.clock_gate().wired.store(true, Ordering::Relaxed);
    }
    let pin = Arc::new(GatePin {
        owner: Arc::downgrade(owner),
        which,
        inputs: FanIn::new(sources),
    });
    owner.clock_gate().pins.lock().push(Arc::clone(&pin));
    Some(SinkPin { sink: pin, line: 0 })
}
