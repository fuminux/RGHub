//! Ядро RGHub: работа с мышами Logitech по HID++ 2.0 без G HUB.
//!
//! Крейт используется и консольной утилитой `rghub`, и GUI `rghub-ui`.

pub mod features;
pub mod hidpp;
pub mod lighting;
pub mod onboard;
pub mod winhid;
