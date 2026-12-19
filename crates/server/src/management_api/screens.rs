//! Screens, their previews, and the secrets their data sources may read.

use std::collections::HashSet;

use afterimage_management_api::server::Extension;
use afterimage_management_api::{error, input, model, output};
use afterimage_render_typst::{Layout, ViewSize};

use super::{Caller, Shared, internal, invalid, wire};
use crate::drawing::Drawable;
use crate::screens::{self, TEMPLATE_NAMES};
use crate::{drawing, showing};

/// Refuses a screen without content, and a mashup with anything besides its
/// views or with as many views as its layout does not have. Which screens a
/// mashup's views may show is the store's to check, in the transaction that
/// writes it.
fn check(document: &model::ScreenDocument) -> Result<(), error::ValidationException> {
    let Some(mashup) = &document.mashup else {
        if document.content.is_none() {
            return Err(invalid(
                "A screen has `content`, unless it is a mashup.".to_owned(),
            ));
        }
        return check_sources(document);
    };
    let own = document.sources.is_some()
        || document.title_bar.is_some()
        || document.content.is_some()
        || document.half_vertical.is_some()
        || document.half_horizontal.is_some()
        || document.quadrant.is_some();
    if own {
        return Err(invalid(
            "A mashup has `mashup` and nothing else: each of its views draws another screen, with that screen's data sources, title bar and content.".to_owned(),
        ));
    }
    let name = mashup.layout.as_str();
    // The model's layouts are the renderer's, as a test below holds.
    let places = Layout::named(name).map_or(0, |layout| layout.places.len());
    let views = mashup.views.inner().len();
    if views != places {
        return Err(invalid(format!(
            "The layout {name} has {places} views, not {views}."
        )));
    }
    Ok(())
}

/// A refusal of the store's is the caller's mistake.
fn stored<T>(result: Result<T, screens::Error>) -> Result<T, Failure> {
    result.map_err(|error| match error {
        screens::Error::Refused(reason) => Failure::Invalid(invalid(reason)),
        screens::Error::Storage(error) => Failure::Internal(internal(&error)),
    })
}

/// A refused document, or a storage failure, as each operation's error.
enum Failure {
    Invalid(error::ValidationException),
    Internal(error::InternalFailure),
}

impl Failure {
    fn answer<E: From<error::ValidationException> + From<error::InternalFailure>>(self) -> E {
        match self {
            Self::Invalid(error) => error.into(),
            Self::Internal(error) => error.into(),
        }
    }
}

/// Refuses a data source named like something templates already read, and one
/// that names a header twice, since header names ignore case.
fn check_sources(document: &model::ScreenDocument) -> Result<(), error::ValidationException> {
    for (name, source) in document.sources.iter().flat_map(model::Sources::inner) {
        if TEMPLATE_NAMES.contains(&name.as_str()) {
            return Err(invalid(format!(
                "A data source cannot be named `{}`: templates read that name already.",
                name.as_str()
            )));
        }
        let mut named = HashSet::new();
        let twice = source
            .headers
            .iter()
            .flat_map(|headers| headers.inner().keys())
            .find(|header| !named.insert(header.as_str().to_ascii_lowercase()));
        if let Some(header) = twice {
            return Err(invalid(format!(
                "The data source `{}` names the header `{}` twice: header names ignore case.",
                name.as_str(),
                header.as_str()
            )));
        }
    }
    Ok(())
}

fn not_found() -> error::NotFound {
    error::NotFound {
        message: "This screen does not exist.".to_owned(),
    }
}

pub async fn list_screens(
    _input: input::ListScreensInput,
    Extension(state): Shared,
    caller: Caller,
) -> Result<output::ListScreensOutput, error::ListScreensError> {
    let screens = state
        .screens
        .list(caller.account.id)
        .await
        .map_err(|error| internal(&error))?;
    Ok(output::ListScreensOutput {
        screens: screens
            .into_iter()
            .map(wire::summary)
            .collect::<Result<_, _>>()?,
    })
}

pub async fn create_screen(
    input: input::CreateScreenInput,
    Extension(state): Shared,
    caller: Caller,
) -> Result<output::CreateScreenOutput, error::CreateScreenError> {
    check(&input.document)?;
    let document = wire::stored_document(&input.document)?;
    let screen = stored(
        state
            .screens
            .create(caller.account.id, input.name.as_str(), &document)
            .await,
    )
    .map_err(Failure::answer::<error::CreateScreenError>)?;
    // Screens are options of each device's "Showing" control.
    state.telemetry.options_changed();
    Ok(output::CreateScreenOutput {
        screen: wire::screen(screen)?,
    })
}

pub async fn get_screen(
    input: input::GetScreenInput,
    Extension(state): Shared,
    caller: Caller,
) -> Result<output::GetScreenOutput, error::GetScreenError> {
    let screen = state
        .screens
        .get(caller.account.id, *input.screen_id.inner())
        .await
        .map_err(|error| internal(&error))?
        .ok_or_else(not_found)?;
    Ok(output::GetScreenOutput {
        screen: wire::screen(screen)?,
    })
}

pub async fn update_screen(
    input: input::UpdateScreenInput,
    Extension(state): Shared,
    caller: Caller,
) -> Result<output::UpdateScreenOutput, error::UpdateScreenError> {
    check(&input.document)?;
    let document = wire::stored_document(&input.document)?;
    let screen = stored(
        state
            .screens
            .update(
                caller.account.id,
                *input.screen_id.inner(),
                input.name.as_str(),
                &document,
            )
            .await,
    )
    .map_err(Failure::answer::<error::UpdateScreenError>)?
    .ok_or_else(not_found)?;
    // Screens are options of each device's "Showing" control.
    state.telemetry.options_changed();
    Ok(output::UpdateScreenOutput {
        screen: wire::screen(screen)?,
    })
}

pub async fn delete_screen(
    input: input::DeleteScreenInput,
    Extension(state): Shared,
    caller: Caller,
) -> Result<output::DeleteScreenOutput, error::DeleteScreenError> {
    let deleted = state
        .screens
        .delete(caller.account.id, *input.screen_id.inner())
        .await
        .map_err(|error| internal(&error))?;
    if !deleted {
        return Err(not_found().into());
    }
    // Screens are options of each device's "Showing" control.
    state.telemetry.options_changed();
    Ok(output::DeleteScreenOutput {})
}

pub async fn preview_screen(
    input: input::PreviewScreenInput,
    Extension(state): Shared,
    caller: Caller,
) -> Result<output::PreviewScreenOutput, error::PreviewScreenError> {
    check(&input.document)?;
    let size = match input.size {
        None | Some(model::ViewSize::Full) => ViewSize::Full,
        Some(model::ViewSize::HalfVertical) => ViewSize::HalfVertical,
        Some(model::ViewSize::HalfHorizontal) => ViewSize::HalfHorizontal,
        Some(model::ViewSize::Quadrant) => ViewSize::Quadrant,
    };
    if input.document.mashup.is_some() && size != ViewSize::Full {
        return Err(invalid("A mashup fills the display, so it takes no size.".to_owned()).into());
    }
    let display = wire::display(input.display);
    let Some((model, palette)) = drawing::drawable(&display.model, &display.palette) else {
        return Err(invalid_display(&display).into());
    };
    let name = match input.device_id {
        Some(id) => {
            state
                .devices
                .get(caller.account.id, *id.inner())
                .await
                .map_err(|error| internal(&error))?
                .ok_or_else(|| error::NotFound {
                    message: "This device does not exist.".to_owned(),
                })?
                .name
        }
        None => "Preview".to_owned(),
    };
    let stored_document = wire::stored_document(&input.document)?;
    let this = input.screen_id.as_ref().map(|id| *id.inner());
    let refused = state
        .screens
        .refusal(caller.account.id, this, &stored_document)
        .await
        .map_err(|error| internal(&error))?;
    if let Some(reason) = refused {
        return Err(invalid(reason).into());
    }
    let document: serde_json::Value =
        serde_json::from_str(&stored_document).map_err(|error| internal(&error))?;
    let drawable = if input.document.mashup.is_some() {
        showing::prepared(&state.screens, caller.account.id, document)
            .await
            .map_err(|error| internal(&error))?
    } else {
        Drawable::Screen { document, size }
    };
    let drawn = state
        .drawing
        .draw(
            drawable,
            &showing::context(&name, model),
            model,
            palette,
            state.clock.now(),
        )
        .await;
    let sources = drawn
        .sources
        .into_iter()
        .filter_map(|(source, answer)| {
            let source = model::Identifier::try_from(source).ok()?;
            let answer = match answer {
                Ok(data) => model::SourceResult::Data(wire::json(data)),
                Err(message) => model::SourceResult::Error(message),
            };
            Some((source, answer))
        })
        .collect();
    Ok(output::PreviewScreenOutput {
        image: drawn
            .image
            .map(|image| aws_smithy_types::Blob::new(image.bytes)),
        sources,
        problems: drawn
            .problems
            .into_iter()
            .map(|problem| model::Problem {
                message: problem.message,
                path: problem.path,
            })
            .collect(),
    })
}

fn invalid_display(display: &crate::devices::Display) -> error::ValidationException {
    invalid(format!(
        "{} with {} is not a display Afterimage can draw: TRMNL's catalogue does not list the pair, or its model takes an image format the renderer does not write.",
        display.model, display.palette
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use afterimage_management_api::model;
    use afterimage_render_typst::LAYOUTS;

    #[test]
    fn the_model_names_the_layouts_the_renderer_draws() {
        let named: BTreeSet<&str> = model::MashupLayout::values().iter().copied().collect();
        let drawn: BTreeSet<&str> = LAYOUTS.iter().map(|layout| layout.name).collect();
        assert_eq!(named, drawn);
    }
}
