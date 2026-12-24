use std::sync::Weak;

use crate::{core::notification::Notification, types::ClosedReason};

#[derive(Clone)]
pub(crate) enum NotificationEvent {
    Add(Box<Notification>),
    Remove(u32, ClosedReason),
    /// The notification's timeout has passed. Not an ID, as another notification
    /// may have taken it over since.
    Expire(Weak<Notification>),
}
