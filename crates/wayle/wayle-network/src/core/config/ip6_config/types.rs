use zbus::{Connection, OwnedObjectPath};

#[doc(hidden)]
pub struct Ip6ConfigParams<'a> {
    pub(crate) connection: &'a Connection,
    pub(crate) path: OwnedObjectPath,
}
