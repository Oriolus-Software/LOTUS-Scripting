//! Abfahrtsliste einer Haltestelle.
//!
//! Departure list of one station.

use serde::{Deserialize, Serialize};

/// Anfrage einer Abfahrtsliste.
///
/// Query for a departure board.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StationPisQuery {
    /// Haltestelle, erkannt am internen Namen, am öffentlichen Namen oder am Kürzel.
    ///
    /// Station, matched against the internal name, the public name or the acronym.
    pub station: String,
    /// Gleise. Eine leere Liste meint alle Gleise der Haltestelle.
    ///
    /// Tracks. An empty list means every track of the station.
    pub tracks: Vec<String>,
    /// Wie weit die Liste in die Zukunft reicht, als Bruchteil eines Tages.
    ///
    /// How far the list reaches into the future, as a fraction of a day.
    pub max_future: f32,
    /// Höchstens so viele Einträge, und zwar die ersten nach der Sortierung. `None` liefert alle.
    ///
    /// At most this many entries, the first ones after sorting. `None` returns all of them.
    pub max_count: Option<usize>,
    /// Sortierung, aufsteigend nach diesem Kriterium. `None` lässt die Reihenfolge der Fahrplandaten.
    ///
    /// Sort order, ascending by this criterion. `None` keeps the order of the timetable data.
    pub sort: Option<StationPisSort>,
    /// ITCS-Server. Ist die Liste leer, gilt ein Fahrzeug als angemeldet, wenn sein
    /// Agent diese Fahrt fährt. Stehen Server darin, gilt es als angemeldet, wenn es
    /// sich an einem dieser Server mit Linie und Kurs angemeldet hat.
    ///
    /// ITCS servers. An empty list treats a vehicle as logged in when its agent runs
    /// the trip. With servers listed, it is logged in when it has registered on one
    /// of them with a line and a course.
    pub itcs_servers: Vec<String>,
    /// Zusätzliche Ausblendung.
    ///
    /// Additional hiding.
    pub filter: StationPisFilter,
}

/// Wonach eine Abfahrtsliste sortiert.
///
/// Beginnt die Fahrt an dieser Haltestelle, tritt bei den Ankunfts-Varianten die Abfahrt an ihre Stelle.
///
/// What a departure board sorts by.
///
/// When the trip starts at this stop, the arrival variants use the departure instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StationPisSort {
    /// Geplante Abfahrt.
    ///
    /// Planned departure.
    PlannedDeparture,
    /// Abfahrt einschließlich Verspätung.
    ///
    /// Departure including the delay.
    Departure,
    /// Geplante Ankunft, oder die geplante Abfahrt, wenn die Fahrt hier beginnt.
    ///
    /// Planned arrival, or the planned departure when the trip starts here.
    PlannedArrival,
    /// Ankunft einschließlich Verspätung, oder die Abfahrt, wenn die Fahrt hier beginnt.
    ///
    /// Arrival including the delay, or the departure when the trip starts here.
    Arrival,
}

/// Welche Fahrten eine Abfahrtsliste ausblendet.
///
/// Which trips a departure board hides.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StationPisFilter {
    /// Betriebsfahrten ausblenden. Das sind Fahrten, deren Ziel die Kennung `Service` hat.
    ///
    /// Hide service trips. A service trip is one whose terminus id is `Service`.
    pub hide_operational: bool,
    /// Fahrten ausblenden, die ab dieser Haltestelle einschließlich nur noch weniger
    /// Halte für Fahrgäste anfahren, als hier angegeben. `0` blendet deshalb keine Fahrt aus.
    ///
    /// Hide trips that, including this stop, still call at fewer passenger stops than this.
    /// `0` hides nothing for this reason.
    pub min_remaining_stops: usize,
    /// Fahrten ausblenden, auf denen kein Fahrzeug ist.
    ///
    /// Hide trips that have no vehicle on them.
    pub hide_without_vehicle: bool,
    /// Fahrten ausblenden, auf denen ein Fahrzeug ist.
    ///
    /// Hide trips that have a vehicle on them.
    pub hide_with_vehicle: bool,
}

/// Eine Abfahrt.
///
/// Zeiten sind Tagesbruchteile. `delay` ist positiv bei Verspätung.
///
/// One departure.
///
/// Times are fractions of a day. `delay` is positive when the trip is late.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StationPisTrip {
    /// Kennung der Fahrt.
    ///
    /// Trip id.
    pub index: i32,
    /// Kennung des Umlaufs, oder `-1`.
    ///
    /// Tour id, or `-1`.
    pub tour_id: i32,
    /// Kategorie der Fahrt.
    ///
    /// Trip category.
    pub category: i32,
    /// Name der Fahrt.
    ///
    /// Trip name.
    pub name: String,
    /// Linie, wie sie die Fahrgastinformation ausgibt.
    ///
    /// Line as shown by the passenger information.
    pub line: String,
    /// Erste Haltestelle der Fahrt.
    ///
    /// First stop of the trip.
    pub start: String,
    /// Letzte Haltestelle der Fahrt.
    ///
    /// Last stop of the trip.
    pub terminus: String,
    /// Geplante Ankunft, Tagesbruchteil.
    ///
    /// Planned arrival, fraction of a day.
    pub arrival_plan: f32,
    /// Ankunft einschließlich Verspätung.
    ///
    /// Arrival including the delay.
    pub arrival: f32,
    /// Ankunft minus jetzt.
    ///
    /// Arrival minus now.
    pub arrival_delta: f32,
    /// Geplante Abfahrt, Tagesbruchteil.
    ///
    /// Planned departure, fraction of a day.
    pub departure_plan: f32,
    /// Abfahrt einschließlich Verspätung.
    ///
    /// Departure including the delay.
    pub departure: f32,
    /// Abfahrt minus jetzt.
    ///
    /// Departure minus now.
    pub departure_delta: f32,
    /// Verspätung als Tagesbruchteil. Positiv heißt zu spät.
    ///
    /// Delay as a fraction of a day. Positive means late.
    pub delay: f32,
    /// Grund der Verspätung, oder `-1`, wenn keiner vorliegt.
    ///
    /// Delay reason, or `-1` when none is known.
    pub delay_reason: i8,
    /// Ein Fahrzeug fährt diese Fahrt und hat die Haltestelle noch nicht verlassen.
    ///
    /// A vehicle is running this trip and has not left the stop yet.
    pub train_logged_in: bool,
    /// Abstand zur Haltestelle in der internen Stationszählung, wenn ein Fahrzeug
    /// die Fahrt fährt. Sonst die Zahl der verbleibenden Fahrgasthalte.
    ///
    /// Distance to the stop in the internal station count while a vehicle runs the
    /// trip. Otherwise the number of remaining passenger stops.
    pub remaining_legs: i32,
    /// Geplantes Gleis.
    ///
    /// Planned track.
    pub track_plan: String,
    /// Aktuelles Gleis.
    ///
    /// Current track.
    pub track: String,
    /// Diese Haltestelle ist die erste Fahrgasthaltestelle der Fahrt.
    ///
    /// This stop is the first passenger stop of the trip.
    pub first: bool,
    /// Diese Haltestelle ist die letzte Fahrgasthaltestelle der Fahrt.
    ///
    /// This stop is the last passenger stop of the trip.
    pub last: bool,
}

/// Ein Halt auf der Via-Zeile einer Abfahrt.
///
/// Der Vektor folgt dem Fahrtverlauf, der nächste Halt zuerst. Die Haltestelle
/// der Anfrage und das Ziel fehlen. Die Auswahl füllt zuerst die Halte höherer
/// Priorität und innerhalb einer Priorität die näheren.
///
/// One stop on a departure's via line.
///
/// The vector follows the trip, the next stop first. The queried stop and the
/// terminus are absent. Selection fills higher priorities first and, within one
/// priority, the nearer stops.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StationPisVia {
    /// FIS des Gleises, sonst FIS der Station, sonst interner Name.
    /// Damit lässt sich die Station in der PIS-Gruppe suchen.
    ///
    /// Track FIS id, otherwise the station FIS id, otherwise the internal name.
    /// This is the key for the station in the PIS group.
    pub fis_id: String,
    /// Öffentlicher Name, sonst interner Name, sonst Kürzel.
    ///
    /// Public name, otherwise the internal name, otherwise the acronym.
    pub name: String,
    /// Stationspriorität. 0 ist die höchste, 7 die niedrigste.
    ///
    /// Station priority. 0 is the highest, 7 the lowest.
    pub priority: i32,
}

impl StationPisQuery {
    /// Holt die Abfahrten zu dieser Anfrage.
    ///
    /// Returns the departures for this query.
    #[cfg(feature = "ffi")]
    pub fn departures(self) -> Vec<StationPisTrip> {
        let query = lotus_script_sys::FfiObject::new(&self);
        let trips = lotus_script_sys::FfiObject::from_packed(unsafe {
            lotus_script_sys::station_pis::departures(query.packed())
        });
        trips.deserialize()
    }

    /// Holt die Via-Halte der Fahrt `trip_index` an der Haltestelle dieser Anfrage.
    ///
    /// `trip_index` ist [`StationPisTrip::index`]. `count` begrenzt die Zahl der Halte.
    /// Haltestelle und Gleise stammen aus dieser Anfrage. Hält die Fahrt dort mehr
    /// als einmal, gilt der erste Halt. Ein leerer Vektor heißt, dass die Fahrt dort
    /// nicht hält oder `count` null ist.
    ///
    /// Returns the via stops of trip `trip_index` at the station of this query.
    ///
    /// `trip_index` is [`StationPisTrip::index`]. `count` limits how many stops are
    /// returned. Station and tracks come from this query. When the trip calls there
    /// more than once, the first call is used. An empty vector means the trip does
    /// not call there, or `count` is zero.
    #[cfg(feature = "ffi")]
    pub fn vias(self, trip_index: i32, count: usize) -> Vec<StationPisVia> {
        let query = lotus_script_sys::FfiObject::new(&self);
        let count = u32::try_from(count).unwrap_or(u32::MAX);
        let vias = lotus_script_sys::FfiObject::from_packed(unsafe {
            lotus_script_sys::station_pis::vias(query.packed(), trip_index, count)
        });
        vias.deserialize()
    }
}
