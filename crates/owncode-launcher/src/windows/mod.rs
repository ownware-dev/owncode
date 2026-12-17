//! Windows OS containment backends (Hardened AppContainer + Nested Job Object and MXC bridge).

#[allow(unsafe_code)]
pub mod acl;
#[allow(unsafe_code)]
pub mod appcontainer;
#[allow(unsafe_code)]
pub mod fs_safe;
#[allow(unsafe_code)]
pub mod handle;
#[allow(unsafe_code)]
pub mod job;
#[allow(unsafe_code)]
pub mod liveness;
pub mod mxc_bridge;
#[allow(unsafe_code)]
pub mod token;
