# xilem_i18n

Fluent-based i18n for Xilem apps. Works on wasm32 targets; filesystem locales and auto-discovery are only available on non-wasm targets.

## Status

Community-maintained external crate. Intended to be merged upstream into Xilem; no published crate yet, with publishing under consideration later.
Repository: https://github.com/Cupnfish/xilem_i18n

## Install (git)

Add to your `Cargo.toml` using the git source:

```toml
[dependencies]
xilem_i18n = { git = "https://github.com/Cupnfish/xilem_i18n", branch = "main" }

# Xilem dependencies (pick what you use)
xilem = { git = "https://github.com/linebender/xilem", branch = "main", default-features = true }
# xilem_web = { git = "https://github.com/linebender/xilem", branch = "main" }
```

## Examples

- `examples/simple.rs` (native Xilem)
- `examples/ftl_files.rs` (load locales from `examples/data/i18n/*.ftl`)
- `web_examples/i18n` (Xilem Web, wasm32)

### Xilem (native)

```rust,ignore
use unic_langid::{LanguageIdentifier, langid};
use xilem::core::Edit;
use xilem::view::{flex_col, label, text_button};
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, WidgetView, WindowOptions, Xilem};
use xilem_i18n::{I18n, I18nConfig, Locale, provide_i18n, t, with_i18n};

struct AppState {
    language: LanguageIdentifier,
    name: String,
}

fn init_i18n(_: &mut AppState) -> I18n {
    I18n::from_config(
        I18nConfig::new(langid!("en-US"))
            .with_locale(Locale::new_static(
                langid!("en-US"),
                "hello = Hello, {$name}!",
            ))
            .with_locale((langid!("es-ES"), "hello = Hola, {$name}!")),
    )
}

fn view_with_i18n(
    i18n: &mut I18n,
    state: &mut AppState,
) -> impl WidgetView<Edit<AppState>> + use<> {
    if i18n.language() != state.language {
        i18n.set_language(state.language.clone());
    }

    flex_col((
        label(t!(i18n, "hello", name: state.name.as_str())),
        text_button("English", |state: &mut AppState| {
            state.language = langid!("en-US");
        }),
        text_button("Espanol", |state: &mut AppState| {
            state.language = langid!("es-ES");
        }),
    ))
}

fn app_logic(_state: &mut AppState) -> impl WidgetView<Edit<AppState>> + use<> {
    provide_i18n(init_i18n, with_i18n(view_with_i18n))
}

fn main() -> Result<(), EventLoopError> {
    let state = AppState {
        language: langid!("en-US"),
        name: "World".to_string(),
    };

    Xilem::new_simple(state, app_logic, WindowOptions::new("xilem_i18n"))
        .run_in(EventLoop::with_user_event())?;
    Ok(())
}
```

### Xilem Web (wasm32)

```rust,ignore
use xilem_i18n::unic_langid::{LanguageIdentifier, langid};
use xilem_web::core::Edit;
use xilem_web::elements::html::{button, div, p};
use xilem_web::interfaces::{Element as _, HtmlDivElement};
use xilem_web::{App, DomFragment, document_body};
use xilem_i18n::{I18n, I18nConfig, Locale, provide_i18n, t, with_i18n};

struct AppState {
    language: LanguageIdentifier,
    name: String,
}

fn init_i18n(_: &mut AppState) -> I18n {
    I18n::from_config(
        I18nConfig::new(langid!("en-US"))
            .with_locale(Locale::new_static(
                langid!("en-US"),
                "hello = Hello, {$name}!",
            ))
            .with_locale((langid!("es-ES"), "hello = Hola, {$name}!")),
    )
}

fn view_with_i18n(
    i18n: &mut I18n,
    state: &mut AppState,
) -> impl HtmlDivElement<Edit<AppState>> + use<> {
    if i18n.language() != state.language {
        i18n.set_language(state.language.clone());
    }

    div((
        p(t!(i18n, "hello", name: state.name.as_str())),
        button("English").on_click(|state: &mut AppState, _| state.language = langid!("en-US")),
        button("Espanol").on_click(|state: &mut AppState, _| state.language = langid!("es-ES")),
    ))
}

fn app_logic(_state: &mut AppState) -> impl DomFragment<Edit<AppState>> + use<> {
    provide_i18n(init_i18n, with_i18n(view_with_i18n))
}

fn main() {
    console_error_panic_hook::set_once();
    App::new(
        document_body(),
        AppState {
            language: langid!("en-US"),
            name: "World".to_string(),
        },
        app_logic,
    )
    .run();
}
```
