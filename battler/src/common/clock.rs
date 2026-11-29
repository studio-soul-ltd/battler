/// A clock used to read the current time to attach to the battle log.
pub trait Clock: Send + Sync {
    /// The current timestamp.
    fn now(&self) -> u128;

    /// A copy of the clock, if it can be copied (used to clone a battle in progress). The
    /// default is `None`.
    fn try_clone_box(&self) -> Option<alloc::boxed::Box<dyn Clock>> {
        None
    }
}

#[cfg(feature = "std")]
pub mod system_time_clock {
    use std::time::{
        SystemTime,
        UNIX_EPOCH,
    };

    use crate::common::Clock;

    pub struct SystemTimeClock;

    impl Clock for SystemTimeClock {
        fn now(&self) -> u128 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis()
        }

        fn try_clone_box(&self) -> Option<alloc::boxed::Box<dyn Clock>> {
            Some(alloc::boxed::Box::new(SystemTimeClock))
        }
    }
}
