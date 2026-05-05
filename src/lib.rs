#![no_std]
#![deny(unsafe_code)]

#[allow(unsafe_code)]
pub mod aot {
    include!(concat!(env!("OUT_DIR"), "/twiddles.rs"));
}

pub mod alias_enforcer;
pub mod field_goldilocks;
pub mod stockham;
