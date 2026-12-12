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
/// `code` ist `Linie`, dann das Trennzeichen U+001F, dann `Kurs`.
///
/// `code` is the line, then the separator U+001F, then the course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerRouteCode {
    pub code: String,
}

message_type!(TriggerRouteCode, "builtin", "trigger_route_code");
