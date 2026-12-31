//! 按运单格式离线识别承运商，不校验运单是否存在。
//!
//! ```
//! use global_logistics_rust::{detect_domestic, detect_global, MatchStatus};
//!
//! let result = detect_domestic("sf1234567890");
//! assert!(result.can_auto_fill());
//! assert_eq!(result.best_match().unwrap().code, "sf");
//!
//! let result = detect_global("7730012345678");
//! assert_eq!(result.status, MatchStatus::Ambiguous);
//! assert!(!result.can_auto_fill());
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod carrier;
mod detector;
mod rules;

pub use carrier::{Carrier, Channel, Detection, MatchStatus};
pub use detector::{detect_domestic, detect_global};
