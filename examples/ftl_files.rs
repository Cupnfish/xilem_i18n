// Copyright 2026 the xilem_i18n Authors
// SPDX-License-Identifier: Apache-2.0

#![expect(missing_docs, reason = "Example")]

use std::path::PathBuf;

use xilem::core::Edit;
use xilem::view::{flex_col, label, text_button};
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, WidgetView, WindowOptions, Xilem};
use xilem_i18n::unic_langid::{LanguageIdentifier, langid};
use xilem_i18n::{I18n, I18nConfig, Locale, provide_i18n, t, with_i18n};

struct AppState {
    language: LanguageIdentifier,
    name: String,
}

fn init_i18n(_: &mut AppState) -> I18n {
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("data")
        .join("i18n");

    I18n::from_config(
        I18nConfig::new(langid!("en-US"))
            .with_locale((langid!("es-ES"), data_dir.join("es-ES.ftl")))
            .with_locale(Locale::new_dynamic(
                langid!("en-US"),
                data_dir.join("en-US.ftl"),
            )),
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

    Xilem::new_simple(state, app_logic, WindowOptions::new("xilem_i18n ftl"))
        .run_in(EventLoop::with_user_event())?;
    Ok(())
}
