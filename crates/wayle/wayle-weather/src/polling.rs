use std::{sync::Arc, time::Duration};

use tokio::time::{interval, sleep};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};
use wayle_core::Property;

use crate::{
    error::{Error, error_chain},
    geocoding,
    model::{LocationQuery, Weather, WeatherProviderKind},
    provider::{ProviderConfig, create_provider},
    service::{WeatherErrorKind, WeatherStatus},
};

const MAX_RETRIES: u32 = 3;
const INITIAL_RETRY_DELAY: Duration = Duration::from_secs(5);
const RATE_LIMIT_DELAY: Duration = Duration::from_secs(60);
/// Without a limit, a request left hanging by a network change blocks polling.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) struct PollingConfig {
    pub kind: WeatherProviderKind,
    pub visual_crossing_key: Option<String>,
    pub weatherapi_key: Option<String>,
    pub location: LocationQuery,
    pub poll_interval: Duration,
}

pub(crate) fn spawn(
    token: CancellationToken,
    weather: Property<Option<Arc<Weather>>>,
    status: Property<WeatherStatus>,
    config: PollingConfig,
) {
    tokio::spawn(async move {
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .unwrap_or_default();
        let mut ticker = interval(config.poll_interval);
        let mut first_tick = true;

        loop {
            tokio::select! {
                () = token.cancelled() => {
                    debug!("weather polling stopped");
                    return;
                }
                _ = ticker.tick() => {
                    if !first_tick && !weather.has_subscribers() {
                        continue;
                    }
                    first_tick = false;

                    // Once cancelled, `status` belongs to the task that replaced this one.
                    let result = tokio::select! {
                        biased;
                        () = token.cancelled() => {
                            debug!("weather polling stopped");
                            return;
                        }
                        result = fetch_with_retry(&client, &config) => result,
                    };

                    match result {
                        Ok(data) => {
                            on_fetch_success(&weather, data);
                            status.set(WeatherStatus::Loaded);
                        }
                        Err(kind) => status.set(WeatherStatus::Error(kind)),
                    }
                }
            }
        }
    });
}

async fn fetch_with_retry(
    client: &reqwest::Client,
    config: &PollingConfig,
) -> Result<Weather, WeatherErrorKind> {
    let provider = create_provider(ProviderConfig {
        kind: config.kind,
        visual_crossing_key: config.visual_crossing_key.as_deref(),
        weatherapi_key: config.weatherapi_key.as_deref(),
    })
    .map_err(|err| {
        warn!(error = %error_chain(&err), "cannot create weather provider");
        WeatherErrorKind::from(&err)
    })?;

    let mut resolved = None;
    for attempt in 1..=MAX_RETRIES {
        let result = async {
            let location = match &resolved {
                Some(location) => location,
                None => resolved.insert(geocoding::resolve(client, &config.location).await?),
            };
            provider.fetch(&config.location, location).await
        }
        .await;

        match result {
            Ok(data) => return Ok(data),
            Err(err) if err.is_retryable() && attempt < MAX_RETRIES => {
                wait_before_retry(&err, attempt).await;
            }
            Err(err) => {
                warn!(error = %error_chain(&err), "cannot fetch weather data");
                return Err(WeatherErrorKind::from(&err));
            }
        }
    }

    unreachable!("retry loop always returns")
}

fn on_fetch_success(weather: &Property<Option<Arc<Weather>>>, data: Weather) {
    debug!(
        city = %data.location.city,
        temp = %data.current.temperature,
        "weather updated"
    );
    weather.set(Some(Arc::new(data)));
}

async fn wait_before_retry(err: &Error, attempt: u32) {
    let delay = retry_delay(err, attempt);
    debug!(
        error = %error_chain(err),
        attempt,
        delay_ms = delay.as_millis(),
        "weather fetch failed, retrying"
    );

    sleep(delay).await;
}

fn retry_delay(err: &Error, attempt: u32) -> Duration {
    if matches!(err, Error::RateLimited { .. }) {
        return RATE_LIMIT_DELAY;
    }
    INITIAL_RETRY_DELAY * 2u32.saturating_pow(attempt - 1)
}
