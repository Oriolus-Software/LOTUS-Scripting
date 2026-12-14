//! Nachrichten, die ein Streckentrigger auslöst oder entgegennimmt.
//!
//! Messages a track trigger emits or accepts.

use serde::{Deserialize, Serialize};

use crate::message::message_type;

/// Betreten oder Verlassen des Wirkradius durch eine Fahrzeugantenne.
///
/// An antenna entered or left the trigger radius.
///
/// Die Antenne steht in [`crate::message::MessageSource::other`] als
/// [`crate::message::OtherMessageSources::TriggerSensor`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TriggerEvent {
    /// Ob die Antenne entlang des Gleises in dieselbe Richtung zeigt wie der Trigger.
    ///
    /// Whether the antenna points the same way along the track as the trigger.
    ///
    /// Die Fahrgeschwindigkeit spielt keine Rolle. Es zählen die Lage des Triggers
    /// zum Gleis, die Lage des Fahrzeugs zum Gleis und die Lage der Antenne im Fahrzeug.
    pub same_direction: bool,
    /// Betreten oder Verlassen.
    ///
    /// Enter or leave.
    pub kind: TriggerKind,
}

impl TriggerEvent {
    /// Gibt `true` zurück, wenn die Antenne den Radius betreten hat.
    ///
    /// Returns `true` if the antenna entered the radius.
    pub fn is_enter(&self) -> bool {
        self.kind.is_enter()
    }

    /// Gibt `true` zurück, wenn die Antenne den Radius verlassen hat.
    ///
    /// Returns `true` if the antenna left the radius.
    pub fn is_leave(&self) -> bool {
        self.kind.is_leave()
    }
}

message_type!(TriggerEvent, "builtin", "trigger_event");

/// Art eines Trigger-Ereignisses.
///
/// Enter or leave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerKind {
    /// Die Antenne hat den Radius betreten.
    ///
    /// The antenna entered the radius.
    Enter,
    /// Die Antenne hat den Radius verlassen.
    ///
    /// The antenna left the radius.
    Leave,
}

impl TriggerKind {
    /// Gibt `true` zurück, wenn der Trigger ein Betreten-Ereignis darstellt.
    ///
    /// Returns `true` if this trigger represents an entry event.
    pub fn is_enter(&self) -> bool {
        matches!(self, Self::Enter)
    }

    /// Gibt `true` zurück, wenn der Trigger ein Verlassen-Ereignis darstellt.
    ///
    /// Returns `true` if this trigger represents a leave event.
    pub fn is_leave(&self) -> bool {
        matches!(self, Self::Leave)
    }
}

/// Weichenlage, die ein Trigger stellen soll.
///
/// Blade a trigger should line.
///
/// Entspricht dem alten `SWITCH`: links war `"0"`, Mitte `"2"`, rechts `"1"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TriggerSwitch {
    /// Fahrstraße am Index 1.
    ///
    /// Route at index 1.
    Left,
    /// Fahrstraße am Index 2.
    ///
    /// Route at index 2.
    Middle,
    /// Fahrstraße am Index 3.
    ///
    /// Route at index 3.
    Right,
    /// Wirft die Weichen der ersten oder zweiten gesetzten Fahrstraße und legt sie wieder zurück.
    ///
    /// Throws the switches of the first or second set route and clears it again.
    Toggle,
}

message_type!(TriggerSwitch, "builtin", "trigger_switch");

/// Routencode, dessen Fahrstraße der Trigger einlegen soll.
///
/// Route code whose route the trigger should set.
///
/// `code` ist dieselbe gepackte Kennung wie in der PIS-Basisgruppe: die unteren 14 Bit
/// sind der Routencode innerhalb der Linie, die Bits darüber die Liniennummer.
///
/// `code` is the same packed identity as in a basic PIS group: the lower 14 bits are
/// the in-line route code and the bits above them are the line number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerRouteCode {
    pub code: u32,
}

impl TriggerRouteCode {
    /// Breite des Routencodes in der gepackten Kennung.
    ///
    /// Width of the in-line route code inside the packed identity.
    pub const ROUTE_BITS: u32 = 14;

    /// Packt Liniennummer und Routencode wie die PIS-Gruppe.
    ///
    /// Packs line number and in-line route code the same way as a PIS group.
    pub fn from_line_code(line: u32, route_code: u32) -> Self {
        let mask = (1 << Self::ROUTE_BITS) - 1;
        Self {
            code: (line << Self::ROUTE_BITS) | (route_code & mask),
        }
    }

    /// Trennt die Kennung in Liniennummer und Routencode.
    ///
    /// Splits the identity into line number and in-line route code.
    pub fn line_code(self) -> (u32, u32) {
        let mask = (1 << Self::ROUTE_BITS) - 1;
        (self.code >> Self::ROUTE_BITS, self.code & mask)
    }
}

message_type!(TriggerRouteCode, "builtin", "trigger_route_code");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_code_uses_the_pis_packing() {
        let packed = TriggerRouteCode::from_line_code(12, 34);
        assert_eq!(packed.code, (12 << 14) | 34);
        assert_eq!(packed.line_code(), (12, 34));
        assert_eq!(
            TriggerRouteCode::from_line_code(3, (1 << 14) + 7).line_code(),
            (3, 7)
        );
    }
}
