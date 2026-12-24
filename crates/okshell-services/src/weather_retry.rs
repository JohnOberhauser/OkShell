//! Refetches the weather when the network comes back, since it's often not up
//! yet when the shell starts.

use crate::NetworkingService;
use futures::StreamExt;
use std::sync::Arc;
use tracing::info;
use wayle_weather::{WeatherErrorKind, WeatherService, WeatherStatus};

pub(crate) fn start(networking: &NetworkingService, weather: Arc<WeatherService>) {
    let mut online_changes = networking.watch_online_changes();
    tokio::spawn(async move {
        while let Some(online) = online_changes.next().await {
            if online && should_retry(&weather.status.get()) {
                info!("Back online, retrying the weather");
                weather.retry();
            }
        }
    });
}

/// Whether being online could fix this status. A fetch still loading began while
/// offline, so it is likely failing or waiting between attempts.
fn should_retry(status: &WeatherStatus) -> bool {
    match status {
        WeatherStatus::Loading => true,
        // `Other` includes replies from a captive portal, which can't be parsed.
        WeatherStatus::Error(WeatherErrorKind::Network | WeatherErrorKind::Other) => true,
        WeatherStatus::Error(
            WeatherErrorKind::ApiKeyMissing { .. }
            | WeatherErrorKind::LocationNotFound { .. }
            | WeatherErrorKind::RateLimited,
        )
        | WeatherStatus::Loaded => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_failures_caused_by_the_network() {
        assert!(should_retry(&WeatherStatus::Loading));
        assert!(should_retry(&WeatherStatus::Error(
            WeatherErrorKind::Network
        )));
        assert!(should_retry(&WeatherStatus::Error(WeatherErrorKind::Other)));
    }

    #[test]
    fn leaves_other_statuses_alone() {
        assert!(!should_retry(&WeatherStatus::Loaded));
        assert!(!should_retry(&WeatherStatus::Error(
            WeatherErrorKind::RateLimited
        )));
        assert!(!should_retry(&WeatherStatus::Error(
            WeatherErrorKind::LocationNotFound {
                query: "Nowhere".into()
            }
        )));
    }
}
