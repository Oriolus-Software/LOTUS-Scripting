//! Niedrigstufige WASM-FFI-Bindungen für LOTUS-Simulator-Scripts.
//!
//! Low-level WASM FFI bindings for LOTUS simulator scripts.
//!
//! Für Addon-Scripts bitte [`lotussim-script`](https://docs.rs/lotussim-script) verwenden,
//! nicht diese Crate direkt einbinden.
//!
//! For addon scripts, depend on [`lotussim-script`](https://docs.rs/lotussim-script)
//! instead of using this crate directly.

use serde::{de::DeserializeOwned, Serialize};

#[no_mangle]
pub extern "C" fn allocate(size: u32) -> u32 {
    unsafe {
        std::alloc::alloc(std::alloc::Layout::from_size_align(size as usize, 8).unwrap()) as u32
    }
}

#[no_mangle]
pub extern "C" fn deallocate(ptr: u32, size: u32) {
    unsafe {
        std::alloc::dealloc(
            ptr as *mut u8,
            std::alloc::Layout::from_size_align(size as usize, 8).unwrap(),
        )
    }
}

pub mod env {
    #[link(wasm_import_module = "env")]
    extern "C" {
        pub fn is_rc() -> bool;
        pub fn module_slot_cockpit_index() -> i32;
        pub fn module_slot_index_in_class_group() -> i32;
        pub fn module_slot_index() -> i32;
    }
}

pub mod assets {
    #[link(wasm_import_module = "assets")]
    extern "C" {
        pub fn preload(id: u64);
    }
}

pub mod time {
    #[link(wasm_import_module = "time")]
    extern "C" {
        pub fn delta_f64() -> f64;
        pub fn ticks_alive() -> u64;
        pub fn game_time() -> i64;
        pub fn idle_until_var_changes(name: u64);
        pub fn idle_for(min_seconds: f64, max_seconds: f64);
        pub fn cancel_idle();
    }
}

pub mod log {
    #[link(wasm_import_module = "log")]
    extern "C" {
        pub fn write(level: i32, message: u64);
    }
}

pub mod messages {
    #[link(wasm_import_module = "messages")]
    extern "C" {
        pub fn take() -> u64;
        pub fn send(target: u64, message: u64);
    }
}

pub mod textures {
    #[link(wasm_import_module = "textures")]
    extern "C" {
        pub fn create(options: u64) -> u32;
        pub fn add_action(texture: u32, options: u64);
        pub fn get_pixel(texture: u32, x: u32, y: u32) -> u32;
        pub fn apply_to(texture: u32, name: u64);
        pub fn flush_actions(texture: u32) -> u32;
        pub fn dispose(texture: u32);
        pub fn fetch_drawable_texture_properties() -> u64;
        pub fn expose(texture: u32, name: u64);
    }
}

pub mod var {
    #[link(wasm_import_module = "var")]
    extern "C" {
        pub fn get_i64(name: u64) -> i64;
        pub fn set_i64(name: u64, value: i64);
        pub fn get_f64(name: u64) -> f64;
        pub fn set_f64(name: u64, value: f64);
        pub fn get_string(name: u64) -> u64;
        pub fn set_string(name: u64, value: u64);
        pub fn get_bool(name: u64) -> i32;
        pub fn set_bool(name: u64, value: i32);
        pub fn get_content_id(name: u64) -> u64;
        pub fn set_content_id(name: u64, value: u64);
    }
}

pub mod rand {
    #[link(wasm_import_module = "rand")]
    extern "C" {
        pub fn f64() -> f64;
        /// Generate a random u64 in the range `min` to `max` inclusive.
        pub fn u64(min: u64, max: u64) -> u64;
        pub fn seed(seed: u64);
        pub fn random_seed();
    }
}

pub mod gizmo {
    #[link(wasm_import_module = "gizmo")]
    extern "C" {
        pub fn draw(gizmo: u64);
    }
}

pub mod action {
    #[link(wasm_import_module = "action")]
    extern "C" {
        pub fn register(action: u64);
        pub fn state(action: u64) -> u64;
    }
}

pub mod axis {
    #[link(wasm_import_module = "axis")]
    extern "C" {
        pub fn register(axis: u64);
        pub fn value(axis: u64) -> f32;
        pub fn center_force(axis: u64, coefficient: f32, saturation: f32, offset: f32);
        pub fn friction(axis: u64, coefficient: f32);
        pub fn vibration(axis: u64, magnitude: f32, frequency_hz: f32);
    }
}

pub mod input {
    #[link(wasm_import_module = "input")]
    extern "C" {
        pub fn mouse_delta() -> u64;
        pub fn mouse_position() -> u64;
        pub fn mouse_steering_mode() -> u32;
    }
}

pub mod font {
    #[link(wasm_import_module = "font")]
    extern "C" {
        pub fn bitmap_font_properties(font: u64) -> u64;

        /// Returns: -1 if the font is not loaded.
        /// Returns: >0 is the width of the text.
        pub fn text_len(font: u64, text: u64, letter_spacing: i32) -> i32;
    }
}

pub mod animation {
    #[link(wasm_import_module = "animation")]
    extern "C" {
        pub fn get_animation_index(name: u64) -> i32;
        pub fn get_animation_global_acceleration_velocity(index: i32) -> u64;
    }
}

pub mod vehicle {
    #[link(wasm_import_module = "vehicle")]
    extern "C" {
        pub fn bogie_is_valid(bogie: u32) -> u32;
        pub fn axle_is_valid(bogie: u32, axle: u32) -> u32;
        pub fn road_axle_is_valid(axle: u32) -> u32;
        pub fn road_wheel_is_valid(axle: u32, wheel: u32) -> u32;
        pub fn pantograph_is_valid(end: u32) -> u32;
        pub fn is_coupled(coupling: u32) -> u32;
        pub fn spawned_inverted_to_train() -> u32;
        pub fn open_bus(coupling: u32, bus: u64);
        pub fn close_bus(coupling: u32, bus: u64);
        pub fn is_bus_open(coupling: u32, bus: u64) -> u32;
        pub fn rail_quality(bogie: u32, axle: u32) -> u32;
        pub fn surface_type(bogie: u32, axle: u32) -> u32;
        pub fn inverse_radius(bogie: u32, axle: u32) -> f32;
        pub fn velocity_vs_ground() -> f32;
        pub fn acceleration_vs_ground() -> f32;
        pub fn set_road_steering_force(force: f32);
        pub fn road_steering_wheel_force() -> f32;
        pub fn set_road_steering_direct(value: f32);
        pub fn set_road_steering_spring_damper_manipulation(
            stiffness_add: f32,
            stiffness_mult: f32,
            damping_add: f32,
            damping_mult: f32,
        );
        pub fn pantograph_height(pantograph: u32) -> f32;
        pub fn pantograph_voltage(pantograph: u32) -> f32;
        pub fn trolley_derail(pantograph: u32) -> u32;
        pub fn trolley_state(pantograph: u32) -> u32;
        pub fn set_traction_force_newton(bogie: u32, axle: u32, value: f32);
        pub fn set_brake_force_newton(bogie: u32, axle: u32, value: f32);
        pub fn set_rail_brake_force_newton(bogie: u32, value: f32);
        pub fn set_wheel_traction_force_newton(axle: u32, wheel: u32, value: f32);
        pub fn set_wheel_brake_force_newton(axle: u32, wheel: u32, value: f32);
        pub fn set_wheel_spring_factor(axle: u32, wheel: u32, value: f32);
    }
}

pub mod sound {
    #[link(wasm_import_module = "sound")]
    extern "C" {
        pub fn prepare(clips: u64) -> u32;
        pub fn play(slot: u64, index: u32, clips: u64);
        pub fn play_prepared(slot: u64, index: u32, prepare: u32);
    }
}

pub mod itcs {
    #[link(wasm_import_module = "itcs")]
    extern "C" {
        pub fn login(server: u64, line: u64, course: u64);
        pub fn logout();
    }
}

pub mod station_pis {
    #[link(wasm_import_module = "station_pis")]
    extern "C" {
        pub fn departures(query: u64) -> u64;
        pub fn vias(query: u64, trip_index: i32, count: u32) -> u64;
    }
}

pub mod pis {
    #[link(wasm_import_module = "pis")]
    extern "C" {
        pub fn select(content_id: u64);
        pub fn get_name() -> u64;
        pub fn get_station(code: u32) -> u64;
        pub fn get_special_char_with_line(line: u32, special_char_code: u32) -> u64;
        pub fn get_route(line: u32, code: u32) -> u64;
        pub fn get_routing_code(line: u32, code: u32) -> u64;
        pub fn get_route_codes_by_line(line: u32) -> u64;
        pub fn get_all_stations() -> u64;
        pub fn get_all_routes() -> u64;
        pub fn get_all_special_chars_with_line(line: u32) -> u64;
        pub fn get_server_name() -> u64;
        pub fn get_sp_content_id(class: u64) -> u64;
        pub fn get_sp_group_strings(content_id: u64) -> u64;
        pub fn get_sp_station_strings(content_id: u64, station_code: u32) -> u64;
        pub fn get_sp_route_data(content_id: u64, line: u32, code: u32) -> u64;
    }
}

pub trait FromFfi {
    type FfiType;
    fn from_ffi(ffi: Self::FfiType) -> Self;
}

impl FromFfi for String {
    type FfiType = u64;
    fn from_ffi(ffi: Self::FfiType) -> Self {
        FfiObject::from_packed(ffi).deserialize()
    }
}

enum FfiObjectData {
    Boxed(Box<[u8]>),
    Raw(*mut u8, usize),
}

impl FfiObjectData {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Boxed(data) => data,
            Self::Raw(ptr, len) => unsafe { std::slice::from_raw_parts(*ptr, *len) },
        }
    }
}

impl Drop for FfiObject {
    fn drop(&mut self) {
        match self.data {
            FfiObjectData::Boxed(_) => {}
            FfiObjectData::Raw(ptr, len) => unsafe {
                std::alloc::dealloc(ptr, std::alloc::Layout::from_size_align(len, 8).unwrap())
            },
        }
    }
}

pub struct FfiObject {
    data: FfiObjectData,
}

impl FfiObject {
    pub fn new<T: Serialize>(value: &T) -> Self {
        let data = rmp_serde::to_vec_named(value)
            .expect("Failed to serialize value")
            .into_boxed_slice();

        Self {
            data: FfiObjectData::Boxed(data),
        }
    }

    pub fn deserialize<T: DeserializeOwned>(&self) -> T {
        rmp_serde::from_slice(self.data.as_slice()).expect("Failed to deserialize value")
    }

    pub fn packed(&self) -> u64 {
        let ptr = self.data.as_slice().as_ptr() as u32;
        let len = self.data.as_slice().len() as u32;

        let mut packed = [0u8; 8];
        packed[..4].copy_from_slice(&ptr.to_be_bytes());
        packed[4..].copy_from_slice(&len.to_be_bytes());

        u64::from_be_bytes(packed)
    }

    pub fn from_packed(packed: u64) -> Self {
        let packed = packed.to_be_bytes();
        let ptr = u32::from_be_bytes(packed[..4].try_into().unwrap());
        let len = u32::from_be_bytes(packed[4..].try_into().unwrap());

        Self {
            data: FfiObjectData::Raw(ptr as *mut u8, len as usize),
        }
    }
}
