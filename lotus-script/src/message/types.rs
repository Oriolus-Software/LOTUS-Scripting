//! Eingebaute Nachrichtentypen für Trigger, Tasten und Zugbildung.
//!
//! Built-in message types for triggers, buttons, and train composition.

use lotus_shared::message::message_type;
use serde::{Deserialize, Serialize};

pub use lotus_shared::trigger::{TriggerEvent, TriggerKind, TriggerLineRoute, TriggerSwitch};

/// Tastendruck- oder Loslass-Ereignis im Cockpit.
///
/// Represents a button press or release event in the cockpit.
///
/// Erfasst Zustandsänderungen von Tasten an verschiedenen Cockpit-Positionen.
///
/// Button events capture state changes of buttons in different cockpit positions,
/// tracking whether they are pressed or released.
#[derive(Debug, Serialize, Deserialize)]
pub struct ButtonEvent {
    /// Eindeutige Kennung des Tastenereignisses.
    ///
    /// Unique identifier for the button event.
    pub id: String,
    /// Aktueller Tastenzustand (`true` = gedrückt, `false` = losgelassen).
    ///
    /// Current state of the button (`true` = pressed, `false` = released).
    pub value: bool,
    /// Cockpit-Index der Taste.
    ///
    /// Cockpit index of this button.
    pub cockpit_index: u8,
}

message_type!(ButtonEvent, "builtin", "button_event");

/// Zustand des Batterieschalters.
///
/// Represents the state of the battery switch.
///
/// Einfacher Boolean-Wrapper: `true` = Batterie ein, `false` = Batterie aus.
///
/// Simple boolean wrapper: `true` = battery on, `false` = battery off.
#[derive(Debug, Serialize, Deserialize)]
pub struct BatterySwitch(pub bool);

message_type!(BatterySwitch, "builtin", "battery_switch");

pub use lotus_shared::vehicle::{
    TrainConfiguration, TrainConfigurationChanged, TrainVehicleConfiguration,
};
