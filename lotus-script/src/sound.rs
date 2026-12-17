//! Abspielen frei wählbarer und zusammengeklebter Sounds.
//!
//! Playing freely chosen and concatenated sounds.

use lotus_script_sys::FfiObject;
use lotus_shared::content::ContentId;

/// Gibt einen Sound-Auftrag auf und liefert sofort die Auftragsnummer.
///
/// Die Clips werden im Hintergrund geladen und zu einem Sample geklebt. `0` bedeutet,
/// dass die Liste leer war und kein Auftrag angelegt wurde.
///
/// Die Nummer kann sofort per Nachricht an andere Module, Fahrzeuge oder Objekte gehen.
/// Die rufen [`play_order`] auf und müssen nicht warten, bis das Sample fertig ist.
///
/// Submits a sound order and returns the order number immediately.
///
/// The clips load in the background and are glued into one sample. `0` means the list
/// was empty and no order was created.
///
/// The number can be sent to other modules, vehicles or objects right away. They call
/// [`play_order`] and do not wait for the sample to finish.
#[must_use]
pub fn order(clips: &[ContentId]) -> u32 {
    let clips = FfiObject::new(&clips);
    unsafe { lotus_script_sys::sound::order(clips.packed()) }
}

/// Spielt die Clips auf einem Sound-Slot dieses Objekts ab.
///
/// Entspricht [`order`] plus [`play_order`] für diesen einen Slot. Der Slot wird sofort
/// scharf geschaltet und startet, sobald das Sample fertig ist.
///
/// Ein späteres `true` der Play-Variable spielt dieses Sample erneut. `false` stoppt
/// und nimmt die Scharfschaltung zurück, wenn sie aus einem früheren Tick stammt.
/// Ein `false` im selben Tick bricht sie nicht ab.
///
/// Plays the clips on one sound slot of this object.
///
/// This is [`order`] plus [`play_order`] for that single slot. The slot is armed
/// immediately and starts once the sample is ready.
///
/// A later `true` on the play variable replays that sample. `false` stops playback and
/// disarms the slot when the arm is from an earlier tick. A `false` in the same tick
/// does not cancel it.
pub fn play(slot: &str, index: u32, clips: &[ContentId]) {
    let slot = FfiObject::new(&slot);
    let clips = FfiObject::new(&clips);
    unsafe { lotus_script_sys::sound::play(slot.packed(), index, clips.packed()) }
}

/// Schaltet einen Sound-Slot auf eine Auftragsnummer scharf.
///
/// `slot` ist der Name des Sound-Slots, `index` die Position im Soundset. Der Slot
/// bleibt stumm, bis der Auftrag fertig ist, und startet dann. Ist das Sample schon
/// fertig, startet er im selben Zug.
///
/// Mehrere Slots, auch in anderen Objekten, können dieselbe Nummer verwenden. Sie
/// teilen sich das eine Sample.
///
/// Arms a sound slot with an order number.
///
/// `slot` is the sound-slot name, `index` the position in the sound set. The slot stays
/// silent until the order is ready, then starts. If the sample is already ready, it
/// starts on this call's turn.
///
/// Several slots, including slots on other objects, can use the same number. They share
/// the one sample.
pub fn play_order(slot: &str, index: u32, order: u32) {
    let slot = FfiObject::new(&slot);
    unsafe { lotus_script_sys::sound::play_order(slot.packed(), index, order) }
}
