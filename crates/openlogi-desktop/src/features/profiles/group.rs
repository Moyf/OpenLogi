//! Edit the name and application membership as one cancellable transaction.
use std::collections::HashSet;

use gpui::{
    App, AppContext as _, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Role, StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::component::{
    Icon, IconName, Selectable as _, WindowExt as _,
    dialog::DialogButtonProps,
    h_flex,
    input::{InputEvent, InputState},
    v_flex,
};

use super::picker::profile_matches_query;
use super::{AppCatalogPicker, CatalogPresentation, ProfileChoice, ProfileCoverage, profile_name};
use crate::state::{AppState, DeviceKey};
use crate::ui::components::{MenuRow, control_input};
use crate::ui::theme::{self, Typography as _};

struct GroupEditor {
    label: Entity<InputState>,
    search: Entity<InputState>,
    catalog: Entity<AppCatalogPicker>,
    coverage: ProfileCoverage,
    initial: Vec<ProfileChoice>,
    selected: Vec<String>,
    error: Option<gpui::SharedString>,
}

pub(super) fn open(
    device: DeviceKey,
    ring: bool,
    profile: ProfileChoice,
    catalog: Entity<AppCatalogPicker>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(state) = AppState::try_read(cx) else {
        return;
    };
    if !state.is_current_device(&device) {
        return;
    }
    let selected = state
        .app_aliases()
        .for_profile_key(&profile.app)
        .map_or_else(
            || vec![profile.app.clone()],
            |(_, alias)| alias.identifiers_here().to_vec(),
        );
    let saved: HashSet<String> = state
        .app_profiles()
        .map(|(id, _)| id.to_string())
        .chain(state.current_action_ring().per_app.into_keys())
        .collect();
    let profiles = saved
        .iter()
        .map(|id| super::profile_choice(state, id, true))
        .collect::<Vec<_>>();
    let coverage = ProfileCoverage::new(&profiles, state.app_aliases());
    // Keep previously bound applications visible even when uninstalled.
    let mut initial: Vec<_> = selected
        .iter()
        .map(|id| ProfileChoice::application(id.clone(), profile_name(state, id)))
        .collect();
    initial.extend(
        state
            .recent_apps()
            .filter(|(id, _)| available(&coverage, id))
            .map(|(id, name)| ProfileChoice::application(id.into(), name.into())),
    );

    let editor = cx.new(|cx: &mut Context<GroupEditor>| {
        let label = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_value(profile.name.clone(), window, cx);
            input
        });
        let search = cx
            .new(|cx| InputState::new(window, cx).placeholder(tr!("profiles.search_applications")));
        cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
        GroupEditor {
            label,
            search,
            catalog,
            coverage,
            initial,
            selected,
            error: None,
        }
    });
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let editor = editor.clone();
        let device = device.clone();
        let app = profile.app.clone();
        dialog
            .width(px(450.))
            .title(tr!("profiles.profile_options"))
            .child(editor.clone())
            .button_props(
                DialogButtonProps::default()
                    .ok_text(tr!("common.save"))
                    .cancel_text(tr!("common.cancel"))
                    .show_cancel(true),
            )
            .on_ok(move |_, _, cx| {
                let draft = editor.read(cx);
                let label = draft.label.read(cx).value().to_string();
                let members = draft.selected.clone();
                let result: Result<(), Option<String>> = AppState::update(cx, |state, cx| {
                    let events = state.edit_profile_group(&device, ring, &app, &label, members)?;
                    events.emit(cx);
                    Ok(())
                });
                match result {
                    Ok(()) => true,
                    Err(detail) => {
                        editor.update(cx, |draft, cx| {
                            draft.error = Some(detail.map_or_else(
                                || tr!("profiles.group_error"),
                                gpui::SharedString::from,
                            ));
                            cx.notify();
                        });
                        false
                    }
                }
            })
    });
}

fn available(coverage: &ProfileCoverage, id: &str) -> bool {
    !coverage.covers(id) && coverage.aliases.owner_here(id).is_none()
}

impl GroupEditor {
    fn member_list(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let pal = theme::palette(cx);
        let query = self.search.read(cx).value().trim().to_lowercase();
        let mut rows = self.initial.clone();
        let observed: HashSet<_> = rows.iter().map(|choice| choice.app.clone()).collect();
        let catalog = self.catalog.read(cx).available_profiles(&observed, |id| {
            observed.contains(id) || !available(&self.coverage, id)
        });
        let status = match catalog {
            CatalogPresentation::Ready(apps) => {
                rows.extend(apps);
                None
            }
            CatalogPresentation::Loading => Some(tr!("profiles.loading_applications")),
            CatalogPresentation::Failed => Some(tr!("profiles.application_catalog_unavailable")),
        };
        let mut seen = HashSet::new();
        rows.retain(|row| seen.insert(row.app.clone()) && profile_matches_query(row, &query));
        let empty = rows.is_empty() && status.is_none();
        v_flex()
            .id("profile-members")
            .w_full()
            .h(px(238.))
            .gap_1()
            .overflow_y_scroll()
            .children(rows.into_iter().map(|row| {
                let id = row.app;
                let checked = self.selected.contains(&id);
                let editor = cx.entity();
                div().flex_none().child(
                    MenuRow::new(format!("profile-member:{id}"))
                        .role(Role::MenuItem)
                        .aria_label(format!("{}: {id}", row.name))
                        .selected(checked)
                        .child(
                            h_flex()
                                .w_full()
                                .min_w_0()
                                .items_center()
                                .gap_2()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .child(div().truncate().text_body().child(row.name))
                                        .child(
                                            div()
                                                .truncate()
                                                .text_caption()
                                                .text_color(pal.text_muted)
                                                .child(id.clone()),
                                        ),
                                )
                                .when(checked, |row| row.child(Icon::new(IconName::Check))),
                        )
                        .on_click(move |_, _, cx| {
                            editor.update(cx, |editor, cx| {
                                if let Some(index) =
                                    editor.selected.iter().position(|app| app == &id)
                                {
                                    editor.selected.remove(index);
                                } else {
                                    editor.selected.push(id.clone());
                                }
                                editor.error = None;
                                cx.notify();
                            });
                        }),
                )
            }))
            .when_some(status, ParentElement::child)
            .when(empty, |list| {
                list.child(tr!("profiles.no_applications_found"))
            })
    }
}

impl Render for GroupEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = theme::palette(cx);
        v_flex()
            .gap_2()
            .child(
                div()
                    .text_caption()
                    .text_color(pal.text_muted)
                    .child(tr!("common.rename")),
            )
            .child(control_input(&self.label))
            .child(
                div()
                    .text_caption()
                    .text_color(pal.text_muted)
                    .child(tr!("profiles.group_hint")),
            )
            .child(
                control_input(&self.search)
                    .prefix(IconName::Search)
                    .cleanable(true),
            )
            .child(self.member_list(cx))
            .when_some(self.error.clone(), |form, error| {
                form.child(
                    div()
                        .text_caption()
                        .text_color(pal.text_danger)
                        .child(error),
                )
            })
    }
}
