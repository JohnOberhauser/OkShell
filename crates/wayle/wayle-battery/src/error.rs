/// Battery service errors.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// D-Bus communication error.
    #[error("dbus operation failed")]
    Dbus(
        #[from]
        #[source]
        zbus::Error,
    ),

    /// Monitoring requires a cancellation token.
    #[error("cannot start monitoring without a cancellation token")]
    MissingCancellationToken,
}
