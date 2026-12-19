/// Implements `PatchField` for types that are patched as a single value:
/// the field is replaced, and subscribers notified, only when it changed.
///
/// ```ignore
/// impl_patch_field!(Position, Orientation);
/// ```
macro_rules! impl_patch_field {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl ::reactive_stores::PatchField for $ty {
                fn patch_field(
                    &mut self,
                    new: Self,
                    path: &::reactive_stores::StorePath,
                    notify: &mut dyn FnMut(&::reactive_stores::StorePath),
                    _keys: ::core::option::Option<&::reactive_stores::KeyMap>,
                ) {
                    if *self != new {
                        *self = new;
                        notify(path);
                    }
                }
            }
        )+
    };
}

/// Declares an `f64` newtype that is clamped to `[min, max]` when built with
/// `new()` and when patched. Equality compares bit patterns so the type can
/// be `Eq`, and `Display` prints two decimal places.
///
/// ```ignore
/// clamped_f64! {
///     pub struct WindowOpacity(0.0, 1.0);
/// }
/// ```
macro_rules! clamped_f64 {
    ($(#[$meta:meta])* $vis:vis struct $name:ident($min:expr, $max:expr);) => {
        $(#[$meta])*
        #[derive(
            Clone,
            Debug,
            ::serde::Serialize,
            ::serde::Deserialize,
            ::reactive_stores::Store,
            ::schemars::JsonSchema,
        )]
        $vis struct $name(f64);

        impl $name {
            pub fn new(v: f64) -> Self {
                Self(v.clamp($min, $max))
            }

            pub fn get(&self) -> f64 {
                self.0
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                write!(f, "{:.2}", self.0)
            }
        }

        impl ::reactive_stores::PatchField for $name {
            fn patch_field(
                &mut self,
                new: Self,
                path: &::reactive_stores::StorePath,
                notify: &mut dyn FnMut(&::reactive_stores::StorePath),
                _keys: ::core::option::Option<&::reactive_stores::KeyMap>,
            ) {
                let clamped = Self::new(new.0);
                if self.0 != clamped.0 {
                    *self = clamped;
                    notify(path);
                }
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.0.to_bits() == other.0.to_bits()
            }
        }

        impl Eq for $name {}
    };
}

pub(crate) use clamped_f64;
pub(crate) use impl_patch_field;
