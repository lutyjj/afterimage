//! Screens, their previews, and the secrets their data sources may read.

use std::collections::HashSet;

use afterimage_management_api::server::Extension;
use afterimage_management_api::{error, input, model, output};
use afterimage_render_typst::{Layout, ViewSize};

use super::{Caller, Shared, State, internal, invalid, wire};
use crate::drawing::Drawable;
use crate::screens::TEMPLATE_NAMES;
use crate::{drawing, showing};

/// Why a document was not taken: it says something the model's shapes cannot
/// refuse, or storage failed while it was checked.
enum Refusal {
    Invalid(error::ValidationException),
    Internal(error::InternalFailure),
}

impl From<error::ValidationException> for Refusal {
    fn from(error: error::ValidationException) -> Self {
        Self::Invalid(error)
    }
}

impl Refusal {
    fn answer<E: From<error::ValidationException> + From<error::InternalFailure>>(self) -> E {
        match self {
            Self::Invalid(error) => error.into(),
            Self::Internal(error) => error.into(),
        }
    }
}

/// Refuses a screen without content, and a mashup with anything besides its
/// views, with as many views as its layout has, or with a view that shows a
/// screen the account does not have, a mashup, or the mashup itself (`this`,
/// the screen the document replaces).
async fn check(
    state: &State,
    account_id: i64,
    this: Option<i64>,
    document: &model::ScreenDocument,
) -> Result<(), Refusal> {
    let Some(mashup) = &document.mashup else {
        if document.content.is_none() {
            return Err(
                invalid("A screen has `content`, unless it is a mashup.".to_owned()).into(),
            );
        }
        return Ok(check_sources(document)?);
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
        )
        .into());
    }
    let name = mashup.layout.as_str();
    let layout = Layout::named(name).ok_or_else(|| {
        Refusal::Internal(internal(&format!("the renderer has no layout {name}")))
    })?;
    let views = mashup.views.inner();
    if views.len() != layout.places.len() {
        return Err(invalid(format!(
            "The layout {name} has {} views, not {}.",
            layout.places.len(),
            views.len()
        ))
        .into());
    }
    for (index, view) in views.iter().enumerate() {
        let Some(id) = view.screen.as_ref().map(|id| *id.inner()) else {
            continue;
        };
        let place = index + 1;
        if Some(id) == this {
            return Err(invalid(format!("View {place} shows the mashup itself.")).into());
        }
        let screen = state
            .screens
            .get(account_id, id)
            .await
            .map_err(|error| Refusal::Internal(internal(&error)))?;
        let Some(screen) = screen else {
            return Err(invalid(format!(
                "View {place} shows screen {id}, which does not exist."
            ))
            .into());
        };
        let shown: serde_json::Value = serde_json::from_str(&screen.document)
            .map_err(|error| Refusal::Internal(internal(&error)))?;
        if shown.get("mashup").is_some() {
            return Err(invalid(format!(
                "View {place} shows {}, a mashup: a view shows a screen that is not one.",
                screen.name
            ))
            .into());
        }
    }
    Ok(())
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
    check(&state, caller.account.id, None, &input.document)
        .await
        .map_err(Refusal::answer::<error::CreateScreenError>)?;
    let document = wire::stored_document(&input.document)?;
    let screen = state
        .screens
        .create(caller.account.id, input.name.as_str(), &document)
        .await
        .map_err(|error| internal(&error))?;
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
    let this = *input.screen_id.inner();
    check(&state, caller.account.id, Some(this), &input.document)
        .await
        .map_err(Refusal::answer::<error::UpdateScreenError>)?;
    let document = wire::stored_document(&input.document)?;
    let screen = state
        .screens
        .update(
            caller.account.id,
            *input.screen_id.inner(),
            input.name.as_str(),
            &document,
        )
        .await
        .map_err(|error| internal(&error))?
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
    check(&state, caller.account.id, None, &input.document)
        .await
        .map_err(Refusal::answer::<error::PreviewScreenError>)?;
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
    let document: serde_json::Value =
        serde_json::from_str(&wire::stored_document(&input.document)?)
            .map_err(|error| internal(&error))?;
    let drawable = if input.document.mashup.is_some() {
        showing::drawable(&state.screens, caller.account.id, document)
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
