// Copyright 2026 the xilem_i18n Authors
// SPDX-License-Identifier: Apache-2.0

//! i18n demo using xilem_i18n.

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
