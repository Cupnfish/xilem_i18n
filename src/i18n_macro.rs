//! Key translation macros.
//!
//! Using file:
//!
//! ```ftl
//! # en-US.ftl
//! #
//! hello = Hello, {$name}!
//! ```

/// Translate message from key, returning `Error` if the id is not found.
#[macro_export]
macro_rules! te {
    ($i18n:expr, $id:expr, $( $name:ident : $value:expr ),* $(,)?) => {
        {
            let mut params_map = $crate::fluent::FluentArgs::new();
            $(
                params_map.set(stringify!($name), $value);
            )*
            ($i18n).try_translate_with_args($id, Some(&params_map))
        }
    };

    ($i18n:expr, $id:expr $(,)?) => {{
            ($i18n).try_translate($id)
    }};
}

/// Translate message from key, panic if the id is not found.
#[macro_export]
macro_rules! t {
    ($i18n:expr, $id:expr, $( $name:ident : $value:expr ),* $(,)?) => {
        $crate::te!($i18n, $id, $( $name : $value ),*).unwrap_or_else(|e| panic!("{}", e.to_string()))
    };

    ($i18n:expr, $id:expr $(,)?) => {{
        $crate::te!($i18n, $id).unwrap_or_else(|e| panic!("{}", e.to_string()))
    }};
}

/// Translate message from key, return error string if no translation is found.
#[macro_export]
macro_rules! tid {
    ($i18n:expr, $id:expr, $( $name:ident : $value:expr ),* $(,)?) => {
        $crate::te!($i18n, $id, $( $name : $value ),*).unwrap_or_else(|e| e.to_string())
    };

    ($i18n:expr, $id:expr $(,)?) => {{
        $crate::te!($i18n, $id).unwrap_or_else(|e| e.to_string())
    }};
}
