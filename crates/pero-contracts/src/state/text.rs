//! The text of the enums without members.

/// Gives an enum without members `as_str` and `Display`, with the text of each variant.
///
/// The texts are the JSON texts of the variants; a unit test of each enum compares the two.
macro_rules! enum_text {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $name {
            /// The text of the value, as JSON writes it.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)+
                }
            }

            /// Every value, in the order of declaration.
            #[cfg(test)]
            pub(crate) const ALL: &'static [$name] = &[$(Self::$variant),+];
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub(crate) use enum_text;

/// Checks that `as_str` and `Display` of every value of an enum equal its JSON text, and
/// that the text reads back as the value.
#[cfg(test)]
pub(crate) fn assert_texts<T>(all: &[T], as_str: fn(T) -> &'static str)
where
    T: Copy + PartialEq + std::fmt::Debug + std::fmt::Display,
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    for value in all {
        let json = serde_json::to_string(value).unwrap();
        assert_eq!(json, format!("\"{}\"", as_str(*value)));
        assert_eq!(value.to_string(), as_str(*value));
        assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), value);
    }
}
